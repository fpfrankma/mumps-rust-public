//! Commands and their arguments.

use crate::ast::*;
use crate::dev::Verb;
use crate::expr::text_of;
use crate::fold;
use crate::names::{self, Use, Word};
use crate::scan::*;
use m_value::err::codes::*;
use m_value::{Code, Val};

/// YottaDB: at most 31 FORs in each other, and this many arguments for one.
const MAX_FORS: u32 = 31;
const MAX_FOR_ARGS: usize = 127;

/// What one written command becomes: usually one node. A postcondition of its own comes from an argument.
type Kinds = Vec<(Option<Expr>, CmdKind)>;
fn one(k: CmdKind) -> R<Kinds> { Ok(vec![(None, k)]) }

/// `*A`, the alias form of a variable: a function named `*` with the variable as its argument, or none for `KILL *`.
fn alias(v: Option<Lvn>) -> Expr { Expr::Fn("*", v.into_iter().map(|v| FnArg::Var(Var::L(v))).collect()) }

impl P<'_> {
    /// All commands up to the end of the text. After an error, `out` keeps the commands before the bad one. A FOR owns the
    /// rest of its line, so an error in there takes the whole FOR with it.
    pub fn commands(&mut self, out: &mut Vec<Cmd>) -> R<()> {
        // Calls in a command that has an error, or that can never run, are not checked.
        let mut live = None;
        loop {
            while matches!(self.peek(), b' ' | b'\t') { self.i += 1 }
            let uses = self.mark().uses;
            let r = if self.stop() { Ok(false) } else { self.command(out).map(|()| true) };
            if let Some(n) = &mut self.notes {
                let dead = |c: &Cmd| never(&c.kind) || c.cond.as_ref().is_some_and(never_true);
                if live.is_none() && out.last().is_some_and(|c| never(&c.kind)) { live = Some(uses) }
                if r.is_err() || live.is_some() || out.last().is_some_and(dead) { n.uses.truncate(live.unwrap_or(uses)) }
            }
            if !r? { return Ok(()) }
        }
    }

    fn command(&mut self, out: &mut Vec<Cmd>) -> R<()> {
        let at = self.i;
        if !self.peek().is_ascii_alphabetic() { return self.bad(CMD) }
        let found = names::command(self.name().unwrap_or(b""));
        if self.peek() == b':' && matches!(found, Some((_, Word::If | Word::Else | Word::For))) { return self.bad(SPOREOL) }
        let cond_at = self.i + 1;
        if let (None, Some(n)) = (found, &mut self.notes) { if self.s.get(self.i) == Some(&b':') { n.soft.push(Bad { code: INVCMD, at }) } }
        let mut cond = if self.eat(b':') { Some(self.expr(EXPR)?) } else { None };
        let cmd = |cond, kind| Cmd { col: at as u32, cond, kind };
        let Some((name, word)) = found else {
            if cond.is_none() && self.peek() == NO_TOKEN {
                // The colon of the postcondition went with the string behind it
                if let Some(n) = &mut self.notes { n.soft.push(Bad { code: INVCMD, at }) }
                return self.bad(SPOREOL);
            }
            if cond.is_none() { return self.bad_at(INVCMD, at) }
            // With a postcondition the error waits until that is true, and the arguments are skipped.
            self.skip_arguments()?;
            out.push(cmd(cond, CmdKind::Error(INVCMD)));
            return Ok(());
        };
        if word == Word::For {
            let kind = self.for_loop()?;
            out.push(cmd(None, kind));
            return Ok(());
        }
        let (has_condition, before) = (cond.is_some(), out.len());
        for (n, (own, kind)) in self.arguments_of(word, name)?.into_iter().enumerate() {
            if n > 0 && has_condition { cond = Some(self.read_again(cond_at)?) }
            let both = match (cond.take(), own) {
                (Some(a), Some(b)) => Some(Expr::Bin(BinOp::AndIf, Box::new(a), Box::new(b))),
                (a, b) => a.or(b),
            };
            out.push(cmd(both, kind));
        }
        if self.stop() || (out.last().is_some_and(|c| skips(&c.kind)) && self.dead_token()) { return Ok(()) }
        // YottaDB drops a command when something follows that does not belong there: `W 5)` writes nothing.
        out.truncate(before);
        self.bad(SPOREOL)
    }
    /// Behind an IF that is false or fails without looking at any variable, YottaDB passes over one token that does not
    /// belong there: `I 0) D` is no error.
    fn dead_token(&mut self) -> bool {
        let from = self.i;
        if self.peek() == b'"' && self.quoted().is_none() { return false }
        self.i = token_end(self.s, from);
        let ok = matches!(self.peek(), b' ' | b'\t');
        if !ok { self.i = from }
        ok
    }
    /// The postcondition once more, for the few commands that turn into several.
    fn read_again(&mut self, at: usize) -> R<Expr> {
        let m = self.mark();
        self.i = at;
        let e = self.expr(EXPR);
        self.back(m);
        e
    }

    /// Goes to the first argument and says whether there is one. Without arguments two blanks follow, or the end.
    fn arguments(&mut self, needed: bool) -> R<bool> {
        if self.end() || self.peek() == b';' { return if needed { self.bad(SPOREOL) } else { Ok(false) } }
        if !self.stop() { return self.bad(SPOREOL) }
        self.i += 1;
        Ok(needed || !self.stop())
    }

    /// Arguments of a command that YottaDB does not know end at the first blank outside a string.
    fn skip_arguments(&mut self) -> R<()> {
        if !self.arguments(false)? { return Ok(()) }
        while !self.stop() {
            match self.peek() {
                b'"' => if self.quoted().is_none() { return self.bad(CMD) },
                c if no_token(c) => return self.bad(CMD),
                _ => self.i += 1,
            }
        }
        Ok(())
    }

    fn list<T>(&mut self, mut f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        let mut v = vec![f(self)?];
        while self.eat(b',') {
            if self.stop() { return self.bad(EXPR) }
            v.push(f(self)?);
        }
        Ok(v)
    }
    /// `@x` as a whole argument stands for a list of arguments. Anything behind it makes it part of a normal one.
    fn whole_indirection(&mut self) -> R<Option<Indir>> {
        if !self.indirect() { return Ok(None) }
        let m = self.mark();
        let i = self.indirection()?;
        if self.stop() || self.peek() == b',' { return Ok(Some(i)) }
        self.back(m);
        Ok(None)
    }
    fn args<T>(&mut self, mut f: impl FnMut(&mut Self) -> R<T>) -> R<Vec<Arg<T>>> { self.list(|p| p.arg(false, &mut f)) }
    fn arg<T>(&mut self, conditions: bool, f: impl FnMut(&mut Self) -> R<T>) -> R<Arg<T>> {
        match self.whole_indirection()? { Some(i) => Ok(Arg::Ind(text_of(i))), None => self.written(conditions, f) }
    }
    fn written<T>(&mut self, conditions: bool, mut f: impl FnMut(&mut Self) -> R<T>) -> R<Arg<T>> {
        let v = f(self)?;
        let cond = if conditions && self.eat(b':') { Some(self.expr(EXPR)?) } else { None };
        Ok(Arg::One { cond, v })
    }
    /// The same where an argument is a value: `@x@(1)` can only be a variable then, so it is one.
    fn value_arg(&mut self, conditions: bool) -> R<Arg<Expr>> {
        match self.whole_indirection()? { Some(i) => Ok(value_of(i)), None => self.written(conditions, |p| p.expr(EXPR)) }
    }

    /// The command's arguments with the cursor behind its name or postcondition.
    fn arguments_of(&mut self, word: Word, name: &'static str) -> R<Kinds> {
        let needed = match word {
            Word::Else | Word::Halt | Word::TCommit | Word::TRestart | Word::ZPlain => {
                if self.arguments(false)? {
                    // These two are read like commands with a list of arguments, only that none is ever right
                    let list = word == Word::Halt || name == "ZCONTINUE";
                    while list && self.eat(b',') { if self.stop() { return self.bad(EXPR) } }
                    return self.bad(SPOREOL);
                }
                return one(match word {
                    Word::Else => CmdKind::Else,
                    Word::Halt => CmdKind::Halt,
                    Word::TCommit => CmdKind::TCommit,
                    Word::TRestart => CmdKind::TRestart,
                    _ => CmdKind::Z(name, vec![]),
                });
            }
            Word::ZInvCmd => {
                self.skip_arguments()?;
                return one(CmdKind::Error(INVCMD));
            }
            Word::Break | Word::Do | Word::H | Word::If | Word::Kill | Word::Lock | Word::New | Word::Quit | Word::TRollback
            | Word::TStart | Word::ZDeallocate | Word::ZGoto | Word::ZListOpt | Word::ZPairs | Word::ZPrint | Word::ZShow
            | Word::ZStep | Word::ZWrite => false,
            _ => true,
        };
        if self.arguments(needed)? { return self.given(word, name) }
        one(match word {
            Word::Break => CmdKind::Break(vec![]),
            Word::Do => {
                if let Some(n) = &mut self.notes { n.block = true }
                CmdKind::DoBlock
            }
            Word::H => CmdKind::Halt,
            Word::If => CmdKind::If(vec![]),
            Word::Kill => CmdKind::Kill(vec![KillArg::All]),
            Word::Lock => CmdKind::Lock(LockKind::Lock, vec![]),
            Word::ZDeallocate => CmdKind::Lock(LockKind::ZDeallocate, vec![]),
            Word::New => CmdKind::New(vec![NewArg::All]),
            Word::Quit => CmdKind::Quit(None),
            Word::TRollback => CmdKind::TRollback(None),
            Word::TStart => CmdKind::TStart { restart: TRestartVars::NoRestart, params: vec![] },
            Word::ZGoto => CmdKind::ZGoto { level: None, to: None },
            Word::ZWrite => CmdKind::ZWrite(vec![ZwrArg::All]),
            _ => CmdKind::Z(name, vec![]),
        })
    }

    /// The arguments, at the first one. Also reads the text of an argument indirection.
    pub fn given(&mut self, word: Word, name: &'static str) -> R<Kinds> {
        let kind = match word {
            Word::Break => return self.breaks(),
            Word::TRollback => {
                let v = self.list(|p| p.expr(EXPR))?;
                return Ok(v.into_iter().map(|e| (None, CmdKind::TRollback(Some(e)))).collect());
            }
            Word::TStart => return self.list(|p| p.tstart()),
            Word::ZGoto => return self.zgoto(),
            Word::Close => CmdKind::Close(self.args(|p| p.device(Verb::Close))?),
            Word::Open => CmdKind::Open(self.args(|p| p.device(Verb::Open))?),
            Word::Use => CmdKind::Use(self.args(|p| p.device(Verb::Use))?),
            Word::Do => CmdKind::Do(self.list(|p| p.do_arg())?),
            Word::Goto => CmdKind::Goto(self.list(|p| {
                let a = p.arg(true, |p| p.goto_arg())?;
                if let Arg::One { cond, .. } = &a { p.after_jump(cond.as_ref()) }
                Ok(a)
            })?),
            Word::H | Word::Hang => CmdKind::Hang(self.list(|p| p.value_arg(false))?),
            Word::If => CmdKind::If(self.list(|p| p.value_arg(false))?),
            Word::Xecute => CmdKind::Xecute(self.list(|p| p.value_arg(true))?),
            Word::Job => CmdKind::Job(self.args(|p| p.job())?),
            Word::Kill => CmdKind::Kill(self.list(|p| p.kill())?),
            Word::KillNode => CmdKind::KillNode(self.args(|p| p.var(VAREXPECTED))?),
            Word::Lock => CmdKind::Lock(LockKind::Lock, self.args(|p| p.lock())?),
            Word::ZAllocate => CmdKind::Lock(LockKind::ZAllocate, self.args(|p| p.names_to_lock(LockOp::Replace, true))?),
            Word::ZDeallocate => CmdKind::Lock(LockKind::ZDeallocate, self.args(|p| p.names_to_lock(LockOp::Replace, false))?),
            Word::Merge => CmdKind::Merge(self.args(|p| p.merge())?),
            Word::New => CmdKind::New(self.list(|p| p.new_arg())?),
            Word::Quit => self.quit()?,
            Word::Read => CmdKind::Read(self.io(true)?),
            Word::Write => CmdKind::Write(self.io(false)?),
            Word::Set => CmdKind::Set(self.args(|p| p.set())?),
            Word::View => CmdKind::View(self.list(|p| p.colons())?),
            Word::ZWrite => CmdKind::ZWrite(self.list(|p| p.zwrite())?),
            Word::ZMessage => CmdKind::Z(name, self.args(|p| Ok(p.colons()?.into_iter().map(Some).collect()))?),
            Word::ZList | Word::ZListOpt => CmdKind::Z(name, self.args(|p| Ok(vec![Some(p.expr(EXPR)?)]))?),
            Word::ZPairs => CmdKind::Z(name, self.args(|p| {
                let mut v = vec![p.before_colon()?];
                if p.eat(b':') { v.push(Some(p.expr(EXPR)?)) }
                Ok(v)
            })?),
            Word::ZMerge => CmdKind::Z(name, self.args(|p| {
                let (to, from) = p.merge()?;
                Ok(vec![Some(Expr::Var(Box::new(to))), Some(Expr::Var(Box::new(from)))])
            })?),
            Word::ZBreak => CmdKind::Z(name, self.args(|p| p.zbreak())?),
            Word::ZPrint => CmdKind::Z(name, self.args(|p| p.zprint())?),
            Word::ZShow => CmdKind::Z(name, self.args(|p| p.zshow())?),
            Word::ZStep => CmdKind::Z(name, self.list(|p| p.zstep())?),
            Word::ZTrigger => CmdKind::Z(name, self.args(|p| {
                if !matches!(p.peek(), b'^' | b'@') { return p.bad(GBLEXPECTED) }
                Ok(vec![Some(Expr::Var(Box::new(p.var(GBLEXPECTED)?)))])
            })?),
            Word::Else | Word::For | Word::Halt | Word::TCommit | Word::TRestart | Word::ZPlain | Word::ZInvCmd => return self.bad(SPOREOL),
        };
        one(kind)
    }

    // ---- FOR, and where control goes

    fn for_loop(&mut self) -> R<CmdKind> {
        if self.fors == MAX_FORS { return self.bad(FOROFLOW) }
        self.arguments(true)?;
        let (mut var, mut args) = (None, vec![]);
        if !matches!(self.peek(), b' ' | b'\t') {
            if self.peek() == b'^' { return self.bad(VAREXPECTED) }
            var = Some(self.var(VAREXPECTED)?);
            self.need(b'=', EQUAL)?;
            args = self.list(|p| p.for_arg())?;
            if args.len() > MAX_FOR_ARGS { return self.bad(MAXFORARGS) }
            if !self.stop() { return self.bad(SPOREOL) }
        }
        let mut body = vec![];
        self.fors += 1;
        self.commands(&mut body)?;
        self.fors -= 1;
        let body = body.into();
        Ok(match var {
            Some(Var::Ind(var)) => CmdKind::ForInd { var, args, body },
            Some(Var::L(v)) => CmdKind::For { var: Some(v), args, body },
            _ => CmdKind::For { var: None, args, body },
        })
    }
    fn for_arg(&mut self) -> R<ForArg> {
        let from = self.expr(EXPR)?;
        if !self.eat(b':') { return Ok(ForArg::Once(from)) }
        let by = self.expr(EXPR)?;
        let to = if self.eat(b':') { Some(self.expr(EXPR)?) } else { None };
        Ok(ForArg::Step { from, by, to })
    }

    fn do_arg(&mut self) -> R<Arg<Call>> {
        if self.peek() != b'&' { return self.arg(true, |p| p.call(false)) }
        // An external call has no place in `Call`; it stands where the label would.
        let label = Some(NameRef::Ind(Box::new(self.external()?)));
        Ok(Arg::One { cond: None, v: Call { to: EntryRef { label, ..EntryRef::default() }, args: None } })
    }
    fn goto_arg(&mut self) -> R<EntryRef> {
        let at = self.i;
        let to = self.entry_ref()?;
        self.note_use(&to, None, at);
        Ok(to)
    }
    fn job(&mut self) -> R<JobArg> {
        // `J ::5` starts the routine it stands in
        let call = if self.peek() == b':' { Call { to: EntryRef::default(), args: None } } else { self.call(true)? };
        let (mut params, mut timeout) = (vec![], None);
        if self.eat(b':') {
            if self.peek() != b':' { params = self.job_params()? }
            if self.eat(b':') { timeout = Some(self.expr(EXPR)?) }
        }
        Ok(JobArg { call, params, timeout })
    }
    fn quit(&mut self) -> R<CmdKind> {
        if self.fors > 0 { return self.bad(QUITARGUSE) }
        let e = if self.star() { alias(Some(self.alias_name(ALIASEXPECTED, ALIASEXPECTED)?)) } else { self.expr(EXPR)? };
        if self.peek() == b',' {
            if !matches!(e, Expr::Fn("*", _)) { return self.bad(QUITARGLST) }
            // More values behind an alias pass, and count for nothing
            while self.eat(b',') { self.expr(EXPR)?; }
        }
        Ok(CmdKind::Quit(Some(e)))
    }
    fn breaks(&mut self) -> R<Kinds> {
        self.list(|p| {
            let e = p.expr(EXPR)?;
            let cond = if p.eat(b':') { Some(p.expr(EXPR)?) } else { None };
            Ok((cond, CmdKind::Break(vec![e])))
        })
    }
    /// `level:entryref:postcondition`
    fn zgoto(&mut self) -> R<Kinds> {
        self.list(|p| {
            let indirect = p.indirect();
            let level = Some(p.expr(EXPR)?);
            if !p.eat(b':') {
                if p.stop() || indirect { return Ok((None, CmdKind::ZGoto { level, to: None })) }
                return p.bad(COLON);
            }
            let to = if p.peek() == b':' { None } else { Some(p.entry_ref()?) };
            let cond = if p.eat(b':') { Some(p.expr(EXPR)?) } else { None };
            p.after_jump(cond.as_ref());
            Ok((cond, CmdKind::ZGoto { level, to }))
        })
    }
    /// Nothing behind a jump that always happens is ever read.
    fn after_jump(&mut self, cond: Option<&Expr>) {
        if cond.and_then(fold::constant).is_some_and(|v| v.truth() == Ok(true)) { self.i = self.s.len() }
    }

    // ---- variables: SET, KILL, NEW, MERGE, LOCK

    /// `*`, but not `**`, which is a token of its own.
    fn star(&mut self) -> bool { self.at(1) != b'*' && self.eat(b'*') }
    /// A local variable. The errors: for a list in parentheses, and for things that are no variable at all.
    fn alias_name(&mut self, list: Code, other: Code) -> R<Lvn> {
        match self.local()? {
            Some(v) => Ok(v),
            None => self.bad(match self.peek() { b'^' | b'$' | b'@' => ALIASEXPECTED, b'(' => list, _ => other }),
        }
    }

    fn set(&mut self) -> R<SetArg> {
        if self.star() { return self.set_alias() }
        let (mut to, mut late) = (vec![], None);
        let multi = self.eat(b'(');
        let indirect = !multi && self.indirect();
        loop {
            if multi && self.peek() == b'*' { return self.bad(NOALIASLIST) }
            match self.target()? { Ok(t) => to.push(t), Err(e) => late = late.or(Some(e)) }
            if !(multi && self.eat(b',')) { break }
        }
        if multi { self.need(b')', RPARENMISSING)? }
        // `S @x` without `=` is an argument indirection, and that is over
        self.need(b'=', if indirect { SPOREOL } else { EQUAL })?;
        let from = self.expr(EXPR)?;
        // A target that cannot be set raises its error before the value is worked out.
        Ok(SetArg { to, multi, from: late.unwrap_or(from) })
    }
    fn set_alias(&mut self) -> R<SetArg> {
        let to = vec![Target::Ind(alias(Some(self.alias_name(NOALIASLIST, VAREXPECTED)?)))];
        self.need(b'=', EQUAL)?;
        let extrinsic = self.peek() == b'$' && self.at(1) == b'$';
        let from = if extrinsic { self.operand(EXPR)? } else { Expr::Var(Box::new(Var::L(self.alias_name(ALIASEXPECTED, ALIASEXPECTED)?))) };
        Ok(SetArg { to, multi: false, from })
    }
    /// The inner `Err` is an error that waits until the SET runs.
    fn target(&mut self) -> R<Result<Target, Expr>> {
        if self.peek() != b'$' { return Ok(Ok(Target::Var(self.var(VAREXPECTED)?))) }
        self.i += 1;
        let at = self.i;
        let Some(name) = self.name() else { return self.bad(VAREXPECTED) };
        if self.peek() != b'(' {
            return Ok(match names::special(name) {
                Some((full, Use::Set | Use::Both)) => Ok(Target::Special(full)),
                Some(_) => Err(self.raise(SVNOSET, at)),
                None => Err(self.raise(INVSVN, at)),
            });
        }
        let z = match names::function(name) {
            Some(("PIECE", _)) => return self.set_piece(false).map(Ok),
            Some(("ZPIECE", _)) => return self.set_piece(true).map(Ok),
            Some(("EXTRACT", _)) => false,
            Some(("ZEXTRACT", _)) => true,
            Some(_) => return self.bad_at(VAREXPECTED, at),
            None => {
                let e = self.raise(INVFCN, at);
                self.skip_parens(CMD)?;
                return Ok(Err(e));
            }
        };
        self.i += 1;
        let v = self.var(VAREXPECTED)?;
        let (from, to) = self.one_or_two()?;
        Ok(Ok(Target::Extract { v, from, to, z }))
    }
    fn set_piece(&mut self, z: bool) -> R<Target> {
        self.i += 1;
        let v = self.var(VAREXPECTED)?;
        self.need(b',', COMMA)?;
        let delim = self.expr(EXPR)?;
        let (from, to) = self.one_or_two()?;
        Ok(Target::Piece { v, delim, from, to, z })
    }
    /// `,from,to)`, both optional.
    fn one_or_two(&mut self) -> R<(Option<Expr>, Option<Expr>)> {
        let from = if self.eat(b',') { Some(self.expr(EXPR)?) } else { None };
        let to = if from.is_some() && self.eat(b',') { Some(self.expr(EXPR)?) } else { None };
        self.need(b')', RPARENMISSING)?;
        Ok((from, to))
    }

    /// `(a,b)` of an exclusive KILL or NEW.
    fn except(&mut self) -> R<Vec<LocalName>> {
        self.i += 1;
        let mut v = vec![self.local_name()?];
        while self.eat(b',') { v.push(self.local_name()?) }
        self.need(b')', RPARENMISSING)?;
        Ok(v)
    }
    fn local_name(&mut self) -> R<LocalName> {
        if self.indirect() { return Ok(LocalName::Ind(text_of(self.indirection()?))) }
        match self.sym() { Some(s) => Ok(LocalName::Name(s)), None => self.bad(VAREXPECTED) }
    }
    fn kill(&mut self) -> R<KillArg> {
        match self.peek() {
            b'*' if self.star() => {
                let v = if self.stop() { None } else { Some(self.alias_name(NOALIASLIST, ALIASEXPECTED)?) };
                return Ok(KillArg::One { cond: None, v: Var::Ind(Indir { name: Box::new(alias(v)), subs: None }) });
            }
            b'(' if self.at(1) == b'*' => return self.bad_at(NOALIASLIST, self.i + 1),
            b'(' => return self.except().map(KillArg::Except),
            _ => {}
        }
        if let Some(i) = self.whole_indirection()? {
            // `K @x@(1)` names one variable, `K @x` may stand for a list
            return Ok(if i.subs.is_some() { KillArg::One { cond: None, v: Var::Ind(i) } } else { KillArg::Ind(*i.name) });
        }
        Ok(KillArg::One { cond: None, v: self.var(VAREXPECTED)? })
    }
    fn new_arg(&mut self) -> R<NewArg> {
        match self.peek() {
            b'(' => self.except().map(NewArg::Except),
            b'@' if self.indirect() => Ok(NewArg::Ind(text_of(self.indirection()?))),
            b'$' => {
                self.i += 1;
                let at = self.i;
                let Some(name) = self.name() else { return self.bad(SVNEXPECTED) };
                Ok(match names::special(name) {
                    Some((full, Use::New | Use::Both)) => NewArg::Special(full),
                    Some(_) => NewArg::Ind(self.raise(SVNONEW, at)),
                    None => NewArg::Ind(self.raise(INVSVN, at)),
                })
            }
            _ => match self.sym() { Some(s) => Ok(NewArg::Name(s)), None => self.bad(VAREXPECTED) },
        }
    }
    fn merge(&mut self) -> R<(Var, Var)> {
        let indirect = self.indirect();
        let to = self.var(VAREXPECTED)?;
        self.need(b'=', if indirect { SPOREOL } else { EQUAL })?;
        Ok((to, self.var(VAREXPECTED)?))
    }
    fn lock(&mut self) -> R<LockArg> {
        let op = match self.peek() { b'+' => LockOp::Plus, b'-' => LockOp::Minus, _ => LockOp::Replace };
        self.i += (op != LockOp::Replace) as usize;
        self.names_to_lock(op, true)
    }
    fn names_to_lock(&mut self, op: LockOp, timed: bool) -> R<LockArg> {
        let names = if self.eat(b'(') {
            let mut v = vec![self.lock_name()?];
            while self.eat(b',') { v.push(self.lock_name()?) }
            self.need(b')', RPARENMISSING)?;
            v
        } else {
            vec![self.lock_name()?]
        };
        let timeout = if timed && self.eat(b':') { Some(self.expr(EXPR)?) } else { None };
        Ok(LockArg { op, names, timeout })
    }
    fn lock_name(&mut self) -> R<Var> {
        match self.peek() {
            b'^' => self.global(LKNAMEXPECTED),
            // `L |env|A`: local names have no environment in the tree, so it is only checked
            b'|' | b'[' => {
                self.environment()?;
                match self.local()? { Some(v) => Ok(Var::L(v)), None => self.bad(LKNAMEXPECTED) }
            }
            _ => self.var(LKNAMEXPECTED),
        }
    }

    // ---- input and output

    fn device(&mut self, verb: Verb) -> R<DevArg> {
        let mut d = DevArg { dev: self.expr(EXPR)?, params: vec![], timeout: None, mnemonic: None };
        if !self.eat(b':') { return Ok(d) }
        if verb != Verb::Open {
            d.params = self.device_params(verb)?;
            return Ok(d);
        }
        if self.peek() != b':' { d.params = self.device_params(verb)? }
        if !self.eat(b':') { return Ok(d) }
        if self.peek() != b':' || self.at(1) == b':' { d.timeout = Some(self.expr(EXPR)?) }
        if self.eat(b':') { d.mnemonic = Some(self.expr(EXPR)?) }
        Ok(d)
    }

    /// READ and WRITE. `!!?5` is one argument but several things to do.
    fn io(&mut self, read: bool) -> R<Vec<Arg<IoArg>>> {
        let mut out = vec![];
        self.list(|p| {
            if !read {
                if let Some(i) = p.whole_indirection()? {
                    out.push(match value_of(i) { Arg::Ind(e) => Arg::Ind(e), Arg::One { v, .. } => io_arg(IoArg::Text(v)) });
                    return Ok(());
                }
            }
            match p.peek() {
                b'!' | b'#' | b'?' => {
                    loop {
                        match p.peek() { b'!' => out.push(io_arg(IoArg::NewLine)), b'#' => out.push(io_arg(IoArg::Page)), _ => break }
                        p.i += 1;
                    }
                    if p.eat(b'?') { out.push(io_arg(IoArg::Tab(p.expr(EXPR)?))) }
                    if p.peek() == b'/' { out.push(io_arg(p.control()?)) }
                }
                b'/' => out.push(io_arg(p.control()?)),
                _ if read => out.push(p.arg(false, |p| p.read())?),
                b'*' if p.star() => {
                    out.push(io_arg(IoArg::Char(p.expr(EXPR)?)));
                }
                first => {
                    let e = p.expr(EXPR)?;
                    // `W A_B` writes piece by piece, but an item that begins with `(` is worked out in full first
                    let whole = first == b'(' && matches!(e, Expr::Bin(BinOp::Cat, ..));
                    out.push(io_arg(IoArg::Text(if whole { Expr::Fn("(", vec![FnArg::Value(e)]) } else { e })));
                }
            }
            Ok(())
        })?;
        Ok(out)
    }
    fn control(&mut self) -> R<IoArg> {
        self.i += 1;
        let Some(name) = self.name() else { return self.bad(CTLMNEXPECTED) };
        let name = name.to_ascii_uppercase();
        if !self.eat(b'(') { return Ok(IoArg::Control(name, vec![])) }
        let mut v = vec![self.expr(EXPR)?];
        while self.eat(b',') { v.push(self.expr(EXPR)?) }
        self.need(b')', COMMAORRPAREXP)?;
        Ok(IoArg::Control(name, v))
    }
    fn read(&mut self) -> R<IoArg> {
        if self.peek() == b'"' {
            return match self.quoted() { Some(t) => Ok(IoArg::Text(Expr::Lit(Val::str(&t)))), None => self.bad(RWARG) };
        }
        let star = self.star();
        let v = self.var(if star { VAREXPECTED } else { RWARG })?;
        if star && self.peek() == b'#' { return self.bad(RWARG) }
        let count = if self.eat(b'#') { Some(self.expr(EXPR)?) } else { None };
        let timeout = if self.eat(b':') { Some(self.expr(EXPR)?) } else { None };
        Ok(IoArg::Var { v, star, count, timeout })
    }

    // ---- transactions

    fn tstart(&mut self) -> R<(Option<Expr>, CmdKind)> {
        let mut indirect = false;
        let restart = match self.peek() {
            b'(' => TRestartVars::Names(self.restart_names()?),
            b'*' => {
                self.i += 1;
                TRestartVars::All
            }
            b'@' => {
                indirect = true;
                TRestartVars::Names(vec![self.local_name()?])
            }
            b':' | b',' => TRestartVars::NoRestart,
            c if starts_name(c) => TRestartVars::Names(vec![self.local_name()?]),
            _ => return self.bad(SPOREOL),
        };
        let restart = match restart { TRestartVars::Names(n) if n.is_empty() => TRestartVars::None, r => r };
        let params = if !indirect && self.eat(b':') { self.tstart_params()? } else { vec![] };
        Ok((None, CmdKind::TStart { restart, params }))
    }
    /// Unlike elsewhere a comma may come last.
    fn restart_names(&mut self) -> R<Vec<LocalName>> {
        self.i += 1;
        let mut v = vec![];
        while self.peek() != b')' {
            v.push(self.local_name()?);
            if !self.eat(b',') { break }
        }
        self.need(b')', RPARENMISSING)?;
        Ok(v)
    }
    fn tstart_params(&mut self) -> R<Vec<DevParam>> {
        let several = self.eat(b'(');
        let mut v = vec![];
        loop {
            let at = self.i;
            let word = self.name().unwrap_or(b"").to_ascii_uppercase();
            match &word[..] {
                b"S" | b"SERIAL" => v.push(DevParam { key: Some(b"SERIAL".to_vec()), val: None }),
                b"T" | b"TRANSACTIONID" => {
                    self.need(b'=', TSTRTPARM)?;
                    v.push(DevParam { key: Some(b"TRANSACTIONID".to_vec()), val: Some(self.expr(EXPR)?) });
                }
                _ => return self.bad_at(TSTRTPARM, at),
            }
            if !several { return Ok(v) }
            if self.eat(b')') { return Ok(v) }
            self.need(b':', TSTRTPARM)?;
        }
    }

    // ---- Z commands

    /// The first part of `a:b`, which may be missing.
    fn before_colon(&mut self) -> R<Option<Expr>> { if self.peek() == b':' { Ok(None) } else { self.expr(EXPR).map(Some) } }
    /// `a:b:c`
    fn colons(&mut self) -> R<Vec<Expr>> {
        let mut v = vec![self.expr(EXPR)?];
        while self.eat(b':') { v.push(self.expr(EXPR)?) }
        Ok(v)
    }
    /// `entryref:action:count`, or `-entryref` and `-*` to take breakpoints away.
    fn zbreak(&mut self) -> R<Vec<Option<Expr>>> {
        if self.eat(b'-') {
            let what = if self.eat(b'*') { Expr::Lit(Val::str(b"*")) } else { Expr::Text(Box::new(self.entry_ref()?)) };
            return Ok(vec![Some(Expr::Un(UnOp::Minus, Box::new(what)))]);
        }
        let mut v = vec![if self.peek() == b':' { None } else { Some(Expr::Text(Box::new(self.entry_ref()?))) }];
        if self.eat(b':') {
            v.push(self.before_colon()?);
            if self.eat(b':') { v.push(Some(self.expr(EXPR)?)) }
        }
        Ok(v)
    }
    /// `entryref` or `entryref:label+offset`
    fn zprint(&mut self) -> R<Vec<Option<Expr>>> {
        let mut v = vec![Some(Expr::Text(Box::new(self.entry_ref()?)))];
        if self.eat(b':') {
            if matches!(self.peek(), b':' | b'^') { return self.bad(SPOREOL) }
            v.push(Some(Expr::Text(Box::new(self.line_ref()?))));
        }
        Ok(v)
    }
    /// `codes:variable:level`
    fn zshow(&mut self) -> R<Vec<Option<Expr>>> {
        let mut v = vec![self.before_colon()?];
        if self.eat(b':') {
            v.push(if self.peek() == b':' { None } else { Some(Expr::Var(Box::new(self.var(VAREXPECTED)?))) });
            if self.eat(b':') { v.push(Some(self.expr(EXPR)?)) }
        }
        Ok(v)
    }
    fn zstep(&mut self) -> R<Arg<Vec<Option<Expr>>>> {
        let at = self.i;
        let Some(word) = self.name() else { return self.bad(ZSTEPARG) };
        let full: &[u8] = match &word.to_ascii_uppercase()[..] {
            b"I" | b"INTO" => b"INTO",
            b"OU" | b"OUTOF" => b"OUTOF",
            b"OV" | b"OVER" => b"OVER",
            _ => return self.bad_at(INVZSTEP, at),
        };
        let mut v = vec![Some(Expr::Lit(Val::str(full)))];
        if self.eat(b':') { v.push(Some(self.expr(EXPR)?)) }
        Ok(Arg::One { cond: None, v })
    }

    fn zwrite(&mut self) -> R<ZwrArg> {
        let from = self.i;
        if self.peek() == b'$' {
            self.i += 1;
            let at = self.i;
            let Some(name) = self.name() else { return self.bad(SVNEXPECTED) };
            if !self.stop() && self.peek() != b',' { return self.bad(SVNEXPECTED) }
            return Ok(match names::special(name) {
                Some((full, _)) => ZwrArg::Pattern([b"$", full.as_bytes()].concat()),
                None => ZwrArg::Ind(self.raise(INVSVN, at)),
            });
        }
        if let Some(i) = self.whole_indirection()? { return Ok(ZwrArg::Ind(text_of(i))) }
        let m = self.mark();
        let plain = self.zwrite_ref()?;
        if !plain { return Ok(ZwrArg::Pattern(self.s[from..self.i].to_vec())) }
        self.back(m);
        Ok(ZwrArg::Var(self.var(VAREXPECTED)?))
    }
    /// Checks one reference; true if it is a plain variable without ranges and patterns.
    fn zwrite_ref(&mut self) -> R<bool> {
        let mut plain = true;
        match self.peek() {
            b'@' if self.indirect() => {
                self.i += 1;
                self.operand(EXPR)?;
                if self.eat(b'@') && self.peek() != b'(' { return self.bad(LPARENMISSING) }
            }
            c => {
                let global = c == b'^';
                self.i += global as usize;
                if self.eat(b'?') {
                    plain = false;
                    self.pattern()?;
                } else if self.name().is_none() && !(global && self.peek() == b'(') {
                    return self.bad(VAREXPECTED);
                }
            }
        }
        if !self.eat(b'(') { return Ok(plain) }
        if self.peek() == b')' { plain = false }
        loop {
            plain &= self.zwrite_sub()?;
            if self.eat(b')') { return Ok(plain) }
            if !self.eat(b',') { return self.bad(COMMA) }
        }
    }
    /// One subscript: a value, `from:to`, `?pattern`, `*` for all further ones, or nothing at all.
    fn zwrite_sub(&mut self) -> R<bool> {
        match self.peek() {
            b',' | b')' => return Ok(false),
            b'*' => {
                self.i += 1;
                return if self.peek() == b')' { Ok(false) } else { self.bad(RPARENMISSING) };
            }
            b'?' => {
                self.i += 1;
                self.pattern()?;
                return if matches!(self.peek(), b',' | b')') { Ok(false) } else { self.bad(ZWRSPONE) };
            }
            b':' => {}
            _ => { self.expr(EXPR)?; }
        }
        if self.peek() != b':' { return Ok(true) }
        while self.eat(b':') {
            if !matches!(self.peek(), b',' | b')') { self.expr(EXPR)?; }
        }
        if matches!(self.peek(), b',' | b')') { Ok(false) } else { self.bad(EXPR) }
    }
}

/// `@x@(1)` as a whole argument where values are wanted can only name a variable; `@x` may be a list of arguments.
fn value_of(i: Indir) -> Arg<Expr> {
    if i.subs.is_none() { return Arg::Ind(*i.name) }
    Arg::One { cond: None, v: Expr::Var(Box::new(Var::Ind(i))) }
}
/// IF with an argument that is false without looking at any variable.
pub(crate) fn never(k: &CmdKind) -> bool {
    let CmdKind::If(args) = k else { return false };
    args.iter().any(|a| matches!(a, Arg::One { v, .. } if never_true(v)))
}
/// The last argument is such a one, or an error that would wait.
fn skips(k: &CmdKind) -> bool {
    matches!(k, CmdKind::If(a) if matches!(a.last(), Some(Arg::One { v, .. }) if never_true(v) || v.raises().is_some()))
}
fn never_true(e: &Expr) -> bool { fold::constant(e).is_some_and(|v| v.truth() == Ok(false)) }
fn io_arg(v: IoArg) -> Arg<IoArg> { Arg::One { cond: None, v } }
