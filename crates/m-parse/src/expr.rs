//! Expressions, variables and entry references. Strictly left to right, no precedence.

use crate::ast::*;
use crate::names::{self, Sig};
use crate::scan::*;
use m_value::err::codes::*;
use m_value::{Code, Num, Val};
use std::mem::take;
use std::sync::atomic::{AtomicBool, Ordering};

/// YottaDB r2.06 has neither `&&` and `!!` nor `^$JOB` and the like, so the parser refuses them as YottaDB does. With
/// this switch on they are accepted. It is meant for programs written for other systems.
pub static EXTENSIONS: AtomicBool = AtomicBool::new(false);
fn extended() -> bool { EXTENSIONS.load(Ordering::Relaxed) }

pub(crate) const MAX_SUBS: usize = 31;
pub(crate) const MAX_ACTUALS: usize = 32;
const SSVNS: [&str; 7] = ["CHARACTER", "DEVICE", "GLOBAL", "JOB", "LOCK", "ROUTINE", "SYSTEM"];

/// What stands between two operands.
enum Op { Two(BinOp), Pattern { not: bool } }

impl<'a> P<'a> {
    /// `miss` is the error when nothing that could begin an expression is there.
    pub fn expr(&mut self, miss: Code) -> R<Expr> {
        let outer = take(&mut self.height);
        let mut left = self.operand(miss)?;
        let mut h = take(&mut self.height) + 1;
        while let Some(op) = self.operator() {
            left = match op {
                Op::Pattern { not } => Expr::Match { v: Box::new(left), pat: self.pat_ref()?, not },
                Op::Two(op) => Expr::Bin(op, Box::new(left), Box::new(self.operand(RHMISSING)?)),
            };
            h = h.max(take(&mut self.height) + 1) + 1;
            if h > MAX_HEIGHT { return self.bad(STACKOFLOW) }
        }
        self.height = outer.max(h);
        Ok(left)
    }

    fn operator(&mut self) -> Option<Op> {
        use BinOp::*;
        let not = self.peek() == b'\'';
        let (c, next) = (self.at(not as usize), self.at(not as usize + 1));
        let (op, len) = match (c, not) {
            // YottaDB takes `'=]`, `'[]` and their like for `']`
            (b'=' | b'<' | b'>' | b'&' | b'!' | b'[' | b'?', true) if next == b']' => (NotFollows, 2),
            (b'?', _) => {
                self.i += 1 + not as usize;
                return Some(Op::Pattern { not });
            }
            (b'=', false) => (Eq, 1),
            (b'=', true) => (NotEq, 1),
            (b'<', false) if next == b'=' => (NotGt, 2),
            (b'<', false) => (Lt, 1),
            (b'<', true) => (NotLt, 1),
            (b'>', false) if next == b'=' => (NotLt, 2),
            (b'>', false) => (Gt, 1),
            (b'>', true) => (NotGt, 1),
            (b'&', false) if next == b'&' && extended() => (AndIf, 2),
            (b'&', false) => (And, 1),
            (b'&', true) => (NotAnd, 1),
            (b'!', false) if next == b'!' && extended() => (OrIf, 2),
            (b'!', false) => (Or, 1),
            (b'!', true) => (NotOr, 1),
            (b'[', false) => (Contains, 1),
            (b'[', true) => (NotContains, 1),
            (b']', false) if next == b']' => (SortsAfter, 2),
            (b']', false) => (Follows, 1),
            (b']', true) if next == b']' => (NotSortsAfter, 2),
            (b']', true) => (NotFollows, 1),
            (b'+', false) => (Add, 1),
            (b'-', false) => (Sub, 1),
            (b'*', false) if next == b'*' => (Pow, 2),
            (b'*', false) => (Mul, 1),
            (b'/', false) => (Div, 1),
            (b'\\', false) => (IntDiv, 1),
            (b'#', false) => (Mod, 1),
            (b'_', false) => (Cat, 1),
            _ => return None,
        };
        self.i += len + not as usize;
        Some(Op::Two(op))
    }

    fn pat_ref(&mut self) -> R<PatRef> {
        if !self.indirect() { return self.pattern().map(PatRef::Fixed) }
        let i = self.indirection()?;
        Ok(PatRef::Ind(Box::new(text_of(i))))
    }

    /// One operand with its signs.
    pub fn operand(&mut self, miss: Code) -> R<Expr> {
        let from = self.i;
        loop {
            match self.peek() {
                // `'=` and the like are one token
                b'\'' if matches!(self.at(1), b'=' | b'<' | b'>' | b'[' | b']' | b'&' | b'!' | b'?') => return self.bad(miss),
                b'+' | b'-' | b'\'' => self.i += 1,
                _ => break,
            }
        }
        let signs = &self.s[from..self.i];
        if signs.len() > MAX_HEIGHT as usize { return self.bad(STACKOFLOW) }
        let mut e = self.atom(miss)?;
        for c in signs.iter().rev() {
            let op = match c { b'+' => UnOp::Plus, b'-' => UnOp::Minus, _ => UnOp::Not };
            e = Expr::Un(op, Box::new(e));
        }
        self.height += signs.len() as u32;
        if self.height > MAX_HEIGHT { return self.bad(STACKOFLOW) }
        Ok(e)
    }

    fn atom(&mut self, miss: Code) -> R<Expr> {
        match self.peek() {
            b'"' => match self.quoted() {
                Some(t) => Ok(Expr::Lit(Val::str(&t))),
                None => self.bad(miss),
            },
            b'0'..=b'9' => Ok(self.number()),
            b'.' if self.at(1).is_ascii_digit() => Ok(self.number()),
            b'(' => self.deeper(|p| {
                p.i += 1;
                let e = p.expr(EXPR)?;
                p.need(b')', RPARENMISSING)?;
                Ok(e)
            }),
            b'$' => self.dollar(miss),
            c if c == b'^' || self.indirect() || starts_name(c) => Ok(Expr::Var(Box::new(self.var(miss)?))),
            b':' => self.bad(EXPR),
            _ => self.bad(miss),
        }
    }

    /// The text of a string literal, or `None` (and no move) when it has no end.
    pub fn quoted(&mut self) -> Option<Vec<u8>> {
        let mut out = vec![];
        let mut i = self.i + 1;
        loop {
            let len = self.s[i..].iter().position(|&c| c == b'"')?;
            out.extend_from_slice(&self.s[i..i + len]);
            i += len + 1;
            if self.s.get(i) != Some(&b'"') { break }
            out.push(b'"');
            i += 1;
        }
        self.i = i;
        Some(out)
    }

    fn digits(&mut self) { while self.peek().is_ascii_digit() { self.i += 1 } }
    pub fn number(&mut self) -> Expr {
        let from = self.i;
        self.digits();
        let whole = self.i;
        if self.eat(b'.') { self.digits() }
        if self.peek() == b'E' {
            let sign = matches!(self.at(1), b'+' | b'-') as usize;
            if self.at(1 + sign).is_ascii_digit() {
                self.i += 1 + sign;
                self.digits();
            }
        }
        let text = &self.s[from..self.i];
        if whole == self.i && text.len() <= 15 {
            return Expr::Lit(Val::Int(text.iter().fold(0, |n, c| n * 10 + (c - b'0') as i64)));
        }
        match Num::parse_prefix(text) {
            Ok(n) => Expr::Lit(n.into()),
            Err(e) => self.raise(e.code, from),
        }
    }

    // ---- variables

    pub fn var(&mut self, miss: Code) -> R<Var> {
        match self.peek() {
            b'^' => self.global(GBLNAME),
            b'@' if self.indirect() => self.indirection().map(Var::Ind),
            _ => match self.local()? { Some(v) => Ok(Var::L(v)), None => self.bad(miss) },
        }
    }
    /// A local variable by name, if one is here.
    pub fn local(&mut self) -> R<Option<Lvn>> {
        let Some(name) = self.sym() else { return Ok(None) };
        Ok(Some(Lvn { name, subs: self.subs_if_any()? }))
    }

    fn subs_if_any(&mut self) -> R<Vec<Expr>> { if self.peek() == b'(' { self.subs() } else { Ok(vec![]) } }
    fn subs(&mut self) -> R<Vec<Expr>> {
        self.deeper(|p| {
            p.i += 1;
            let mut v = vec![p.expr(EXPR)?];
            while p.peek() == b',' {
                if v.len() == MAX_SUBS { return p.bad(MAXNRSUBSCRIPTS) }
                p.i += 1;
                v.push(p.expr(EXPR)?);
            }
            p.need(b')', RPARENMISSING)?;
            Ok(v)
        })
    }

    /// `miss` is the error for `^` with nothing usable behind it. LOCK has its own, and takes no naked reference.
    pub fn global(&mut self, miss: Code) -> R<Var> {
        self.i += 1;
        let env = self.environment()?;
        if let Some(name) = self.sym() { return Ok(Var::G(Gvn::Full { name, subs: self.subs_if_any()?, env })) }
        if !env.is_empty() { return self.bad(GVNAKEDEXTNM) }
        match self.peek() {
            b'(' if miss == GBLNAME => Ok(Var::G(Gvn::Naked(self.subs()?))),
            b'$' if extended() => self.ssvn(miss),
            _ => self.bad(miss),
        }
    }
    /// `|env|` or `[env]`
    pub fn environment(&mut self) -> R<Vec<Expr>> {
        let close = match self.peek() { b'|' => b'|', b'[' => b']', _ => return Ok(vec![]) };
        self.deeper(|p| {
            p.i += 1;
            // One or two. Within brackets an operator needs parentheses, because `]` is one itself.
            let one = |p: &mut Self| if close == b']' { p.operand(EXPR) } else { p.expr(EXPR) };
            let mut v = vec![one(p)?];
            if p.eat(b',') { v.push(one(p)?) }
            p.need(close, EXTGBLDEL)?;
            Ok(v)
        })
    }
    fn ssvn(&mut self, miss: Code) -> R<Var> {
        let from = self.i;
        self.i += 1;
        let name = self.name().unwrap_or(b"").to_ascii_uppercase();
        let fits = |full: &&&str| full.as_bytes() == name || (name.len() == 1 && full.as_bytes()[0] == name[0]);
        match SSVNS.iter().find(fits) {
            Some(n) => Ok(Var::Ssvn(n, self.subs_if_any()?)),
            None => self.bad_at(miss, from),
        }
    }

    /// `@x` or `@x@(1,2)`
    pub fn indirection(&mut self) -> R<Indir> {
        self.deeper(|p| {
            p.i += 1;
            let name = Box::new(p.operand(EXPR)?);
            if !p.eat(b'@') { return Ok(Indir { name, subs: None }) }
            if p.peek() != b'(' { return p.bad(LPARENMISSING) }
            Ok(Indir { name, subs: Some(p.late_subs()?) })
        })
    }

    /// The subscripts of `@x@(...)` are text to YottaDB until the line runs. Until then it wants only the parentheses to
    /// match, so an error in there waits, and its compiler does not mention it.
    fn late_subs(&mut self) -> R<Vec<Expr>> {
        let m = self.mark();
        let r = self.subs();
        self.forget(&m);
        let Err(b) = r else { return r };
        self.back(m);
        self.skip_parens(RPARENMISSING)?;
        Ok(vec![Expr::raise(b.code)])
    }

    // ---- what begins with $

    /// `miss` is the error for a byte that is no token, in the parentheses of a function that YottaDB does not know.
    fn dollar(&mut self, miss: Code) -> R<Expr> {
        self.i += 1;
        match self.peek() {
            b'$' => {
                self.i += 1;
                self.extrinsic().map(|c| Expr::Extrinsic(Box::new(c)))
            }
            b'&' => self.external(),
            c if starts_name(c) => self.intrinsic(miss),
            _ => self.bad(FCNSVNEXPECTED),
        }
    }

    fn intrinsic(&mut self, miss: Code) -> R<Expr> {
        let at = self.i;
        let name = self.name().unwrap_or(b"");
        if self.peek() != b'(' {
            return Ok(match names::special(name) { Some((full, _)) => Expr::Special(full), None => self.raise(INVSVN, at) });
        }
        let Some((full, sig)) = names::function(name) else {
            let e = self.raise(INVFCN, at);
            self.skip_parens(miss)?;
            return Ok(e);
        };
        self.deeper(|p| { p.i += 1; p.function(full, sig) })
    }

    /// Passes over text in parentheses that YottaDB does not read: the arguments of a function that it does not know, or
    /// subscripts behind an indirection. `spoiled` is the error for a byte that belongs to no token.
    pub fn skip_parens(&mut self, spoiled: Code) -> R<()> {
        let mut open = 0;
        loop {
            match self.peek() {
                _ if self.end() => return self.bad(RPARENMISSING),
                b' ' | b'\t' | b';' => return self.bad(RPARENMISSING),
                c if no_token(c) => return self.bad(spoiled),
                b'(' => open += 1,
                b')' => open -= 1,
                b'"' => {
                    if self.quoted().is_none() { return self.bad(spoiled) }
                    continue;
                }
                _ => {}
            }
            self.i += 1;
            if open == 0 { return Ok(()) }
        }
    }

    fn function(&mut self, name: &'static str, sig: Sig) -> R<Expr> {
        let mut a = vec![];
        match sig {
            Sig::V(min, max) => self.values(&mut a, min, max, COMMA)?,
            Sig::E(min, max) => self.values(&mut a, min, max, EXPR)?,
            Sig::Gap(_, max) => self.gaps(&mut a, max, false)?,
            Sig::Loose(_, max) => self.gaps(&mut a, max, true)?,
            Sig::Var(more) => {
                let from = self.i;
                match self.var(VAREXPECTED) {
                    Ok(v) => a.push(FnArg::Var(v)),
                    // $NAME has its own words for a list of subscripts that does not go on
                    Err(b) if name == "NAME" && b.code == RPARENMISSING && self.s[from] != b'@' && open_parens(&self.s[from..b.at]) == 1 => {
                        return self.bad_at(COMMA, b.at);
                    }
                    Err(b) => return Err(b),
                }
                self.more_values(&mut a, more)?;
                if name == "QUERY" { self.check_direction(&a)? }
            }
            Sig::Incr => {
                a.push(FnArg::Var(self.var(EXPR)?));
                self.more_values(&mut a, 1)?;
            }
            Sig::Next => {
                let at = self.i;
                let v = self.var(VAREXPECTED)?;
                if matches!(&v, Var::L(v) if v.subs.is_empty()) { return self.bad_at(LVORDERARG, at) }
                a.push(FnArg::Var(v));
            }
            Sig::Handle => {
                if self.peek() == b'^' { return self.bad(NAMEEXPECTED) }
                a.push(FnArg::Var(self.var(VAREXPECTED)?));
            }
            Sig::Global => {
                if !matches!(self.peek(), b'^' | b'@') { return self.bad(VAREXPECTED) }
                a.push(FnArg::Var(self.var(VAREXPECTED)?));
            }
            Sig::Select => return self.select(),
            Sig::Text => return self.text(),
            Sig::Socket => self.socket(&mut a)?,
            Sig::Convert => self.convert(&mut a)?,
        }
        self.need(b')', RPARENMISSING)?;
        Ok(Expr::Fn(name, a))
    }

    fn value(&mut self, a: &mut Vec<FnArg>) -> R<()> {
        a.push(FnArg::Value(self.expr(EXPR)?));
        Ok(())
    }
    fn more_values(&mut self, a: &mut Vec<FnArg>, more: u8) -> R<()> {
        for _ in 0..more { if self.eat(b',') { self.value(a)? } else { break } }
        Ok(())
    }
    fn values(&mut self, a: &mut Vec<FnArg>, min: u8, max: u8, miss: Code) -> R<()> {
        if min == 0 && self.peek() == b')' { return Ok(()) }
        self.value(a)?;
        while a.len() < max as usize && self.eat(b',') { self.value(a)? }
        if a.len() < min as usize { return self.bad(miss) }
        if max == 255 && self.peek() == b',' { return self.bad(FCHARMAXARGS) }
        Ok(())
    }
    /// Arguments after the first may be left out; `loose` allows that for the last one too.
    fn gaps(&mut self, a: &mut Vec<FnArg>, max: u8, loose: bool) -> R<()> {
        self.value(a)?;
        while a.len() < max as usize && self.eat(b',') {
            match self.peek() {
                b',' => a.push(FnArg::Omitted),
                b')' if loose => a.push(FnArg::Omitted),
                _ => self.value(a)?,
            }
        }
        Ok(())
    }
    /// $QUERY's second argument, when it is a literal, must be 1 or -1.
    fn check_direction(&mut self, a: &[FnArg]) -> R<()> {
        let Some(FnArg::Value(e)) = a.get(1) else { return Ok(()) };
        match crate::fold::constant(e).map(|v| v.int()) {
            Some(Ok(1 | -1)) | None => Ok(()),
            _ => self.bad(QUERY2),
        }
    }
    /// $ZSOCKET(device,keyword,index,delimiter). YottaDB takes any character for the first comma.
    fn socket(&mut self, a: &mut Vec<FnArg>) -> R<()> {
        if self.peek() == b',' { a.push(FnArg::Omitted) } else { self.value(a)? }
        if !self.end() { self.i += 1 }
        self.value(a)?;
        if !self.eat(b',') { return Ok(()) }
        if matches!(self.peek(), b',' | b')') { a.push(FnArg::Omitted) } else { self.value(a)? }
        self.more_values(a, 1)?;
        if self.peek() == b',' { return self.bad(MAXARGCNT) }
        Ok(())
    }
    /// $ZCONVERT(string,to) or (string,from,to). A literal `from` must be one YottaDB knows.
    fn convert(&mut self, a: &mut Vec<FnArg>) -> R<()> {
        self.value(a)?;
        if !self.eat(b',') { return self.bad(COMMA) }
        self.value(a)?;
        if self.peek() != b',' { return Ok(()) }
        if let Some(FnArg::Value(Expr::Lit(v))) = a.last() {
            let known = [&b"DEC"[..], b"HEX", b"UTF-8", b"UTF-16", b"UTF-16LE", b"UTF-16BE"];
            if !known.contains(&&*v.bytes().to_ascii_uppercase()) { return self.bad(INVZCONVERT) }
        }
        self.more_values(a, 1)
    }

    fn select(&mut self) -> R<Expr> {
        let mut v = vec![];
        loop {
            let when = self.expr(EXPR)?;
            self.need(b':', COLON)?;
            v.push((when, self.expr(EXPR)?));
            if !self.eat(b',') { break }
        }
        self.need(b')', RPARENMISSING)?;
        Ok(Expr::Select(v))
    }

    fn text(&mut self) -> R<Expr> {
        if !matches!(self.peek(), b'+' | b'^' | b'@' | b'0'..=b'9') && !starts_name(self.peek()) { return self.bad(TEXTARG) }
        let from = self.i;
        let e = match self.entry_ref() {
            Err(b) if b.code == LABELEXPECTED && b.at == from => return self.bad_at(TEXTARG, from),
            r => r?,
        };
        self.need(b')', RPARENMISSING)?;
        Ok(Expr::Text(Box::new(e)))
    }

    // ---- entry references and calls

    /// A name or `@x`.
    fn name_ref(&mut self, name: impl FnOnce(&mut Self) -> Option<Sym>, miss: Code) -> R<NameRef> {
        if self.indirect() { return Ok(NameRef::Ind(Box::new(text_of(self.indirection()?)))) }
        match name(self) { Some(s) => Ok(NameRef::Name(s)), None => self.bad(miss) }
    }
    fn routine(&mut self) -> R<Option<NameRef>> {
        if !self.eat(b'^') { return Ok(None) }
        self.name_ref(|p| p.sym(), RTNNAME).map(Some)
    }
    /// `label+offset`
    pub fn line_ref(&mut self) -> R<EntryRef> {
        let label = if self.peek() == b'+' { None } else { Some(self.name_ref(|p| p.label(), LABELEXPECTED)?) };
        let offset = if self.eat(b'+') { Some(self.expr(EXPR)?) } else { None };
        Ok(EntryRef { label, offset, routine: None })
    }
    /// `label+offset^routine`
    pub fn entry_ref(&mut self) -> R<EntryRef> {
        let line = if self.peek() == b'^' { EntryRef::default() } else { self.line_ref()? };
        Ok(EntryRef { routine: self.routine()?, ..line })
    }

    /// After `$$`.
    fn extrinsic(&mut self) -> R<Call> {
        let label = if self.peek() == b'^' { None } else { Some(self.name_ref(|p| p.label(), LABELEXPECTED)?) };
        let to = EntryRef { label, offset: None, routine: self.routine()? };
        let (at, mut starts) = (self.i, vec![]);
        let args = self.actuals_if_any(false, &mut starts)?;
        // YottaDB is one token ahead when it notes the place
        let ahead = if args.is_some() { 1 } else if self.peek() == b';' { self.s.len() - at } else { !self.end() as usize };
        self.note_use(&to, Some(starts), at + ahead);
        Ok(Call { to, args })
    }
    /// What DO and JOB call.
    pub fn call(&mut self, job: bool) -> R<Call> {
        if job && self.peek() == b'+' { return self.bad(LABELEXPECTED) }
        let to = self.entry_ref()?;
        if to.offset.is_some() && self.peek() == b'(' && !job { return self.bad(ACTOFFSET) }
        let (at, mut starts) = (self.i + 1, vec![]);
        let args = self.actuals_if_any(job, &mut starts)?;
        if !job { self.note_use(&to, args.is_some().then_some(starts), at) }
        Ok(Call { to, args })
    }
    /// At `&`: `&package.name^x(args)`
    pub fn external(&mut self) -> R<Expr> {
        self.i += 1;
        let from = self.i;
        // `&^x` and `&x^` pass too, and fail when they are called
        let mut named = self.name().is_some();
        if named && self.peek() == b'.' && !self.at(1).is_ascii_digit() {
            self.i += 1;
            if self.name().is_none() && self.peek() != b'^' { return self.bad(RTNNAME) }
        }
        if self.eat(b'^') { named |= self.name().is_some() }
        if !named { return self.bad(RTNNAME) }
        let name = self.s[from..self.i].to_vec();
        Ok(Expr::External(name, self.actuals_if_any(false, &mut vec![])?.unwrap_or_default()))
    }

    /// `starts` gets the place of each parameter if this is a check of a routine.
    fn actuals_if_any(&mut self, job: bool, starts: &mut Vec<usize>) -> R<Option<Vec<Actual>>> {
        if self.peek() != b'(' { return Ok(None) }
        self.deeper(|p| {
            p.i += 1;
            if p.eat(b')') { return Ok(Some(vec![])) }
            let mut v = vec![];
            loop {
                if v.len() == MAX_ACTUALS { return p.bad(MAXACTARG) }
                if p.notes.is_some() { starts.push(p.i) }
                v.push(p.actual(job)?);
                if !p.eat(b',') { break }
            }
            p.need(b')', COMMAORRPAREXP)?;
            Ok(Some(v))
        })
    }
    fn actual(&mut self, job: bool) -> R<Actual> {
        match self.peek() {
            b',' | b')' => Ok(Actual::Omitted),
            b'.' if !self.at(1).is_ascii_digit() => {
                if job { return self.bad(JOBACTREF) }
                self.i += 1;
                if self.indirect() { return self.indirection().map(Actual::ByRefInd) }
                match self.sym() { Some(name) => Ok(Actual::ByRef(Lvn { name, subs: vec![] })), None => self.bad(NAMEEXPECTED) }
            }
            _ => Ok(Actual::Value(self.expr(EXPR)?)),
        }
    }
}

/// The text that stands in the place of `@x` or `@x@(1,2)`: the value of `x`, or the name built from it and the subscripts.
/// How many parentheses are open at the end of the text.
fn open_parens(s: &[u8]) -> usize {
    let (mut i, mut n) = (0, 0usize);
    while i < s.len() {
        match s[i] { b'(' => n += 1, b')' => n = n.saturating_sub(1), _ => {} }
        i = token_end(s, i);
    }
    n
}

pub(crate) fn text_of(i: Indir) -> Expr {
    if i.subs.is_none() { return *i.name }
    Expr::Fn("NAME", vec![FnArg::Var(Var::Ind(i))])
}
