//! Syntax tree to instructions.

use crate::code::*;
use crate::order::{plan, rearrange, together, Plan};
use m_parse::{self as ast, Arg, BinOp, Cmd, CmdKind, Expr, FnArg, Sym, UnOp, Var};
use m_value::Val;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub fn routine(r: ast::Routine) -> Rtn {
    let lines = r.lines.iter().zip(&r.src).map(|(x, src)| Line {
        label: x.label,
        formals: x.formals.as_ref().map(|f| f.clone().into_boxed_slice()),
        level: x.level,
        code: Lower::new(Some(src)).code(&x.cmds),
    });
    Rtn { name: r.name, lines: lines.collect(), labels: r.labels, src: r.src }
}
/// Text compiled at run time: XECUTE, traps, direct mode.
pub fn commands(c: &[Cmd]) -> Code { Lower::new(None).code(c) }
/// Argument indirection.
pub fn command(k: &CmdKind) -> Code {
    let mut out = vec![];
    Lower::new(None).kind(k, &mut out);
    out.into()
}
pub fn params(p: &[ast::DevParam]) -> Box<[ParIr]> { Lower::new(None).params(p) }
pub fn expr(e: &Expr) -> Ex { Lower::new(None).ex(e) }
pub fn var(v: &Var) -> VRef { Lower::new(None).var(v) }
pub fn entry(e: &ast::EntryRef) -> Entry { Lower::new(None).entry(e) }

struct Lower<'a> {
    /// The source, for a line of a routine: XECUTE of a literal may be put in line there.
    line: Option<&'a [u8]>,
    /// Making the second form of an expression, see `Ex::Retry`: its parts need none of their own.
    second: Cell<bool>,
}
impl<'a> Lower<'a> { fn new(line: Option<&'a [u8]>) -> Lower<'a> { Lower { line, second: Cell::new(false) } } }

fn boxed<T, U>(v: &[T], f: impl FnMut(&T) -> U) -> Box<[U]> { v.iter().map(f).collect() }
/// The variable that a SET sets, and to what. None for other kinds of targets.
pub fn appended(k: &K) -> Option<(Sym, &[Ex], &Ex)> {
    match k {
        K::SetL(s, from) => Some((*s, &[], from)),
        K::SetL1(s, ab) => Some((*s, std::slice::from_ref(&ab.0), &ab.1)),
        K::Set(x) => match &x.to[..] { [Tgt::Var(VRef::L(s, subs))] => Some((*s, subs, &x.from)), _ => None },
        _ => None,
    }
}
/// The same subscripts, made of nothing but plain variables and literals: it does not matter how often they are evaluated.
fn same_plain(a: &[Ex], b: &[Ex]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| match (a, b) {
        (Ex::L(a), Ex::L(b)) => a == b,
        (Ex::Lit(a), Ex::Lit(b)) => a == b,
        (Ex::Bin(o, a), Ex::Bin(p, b)) => o == p && same_plain(std::slice::from_ref(&a.0), std::slice::from_ref(&b.0)) && same_plain(std::slice::from_ref(&a.1), std::slice::from_ref(&b.1)),
        _ => false,
    })
}
fn cat_parts<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Bin(BinOp::Cat, a, b) => { cat_parts(a, out); cat_parts(b, out) }
        e => out.push(e),
    }
}
/// $CHAR of numbers, and what is joined from such parts, as one literal. Only WRITE needs this.
fn constant(e: Ex) -> Ex {
    fn bytes(e: &Ex, to: &mut Vec<u8>) -> bool {
        match e {
            Ex::Lit(v) => to.extend_from_slice(&v.bytes()),
            Ex::Fn(F::Char, a) => {
                for a in a.iter() {
                    let Fa::E(Ex::Lit(v)) = a else { return false };
                    let Ok(n) = v.int() else { return false };
                    if let Ok(c) = u8::try_from(n) { to.push(c) }
                }
            }
            Ex::Cat(p) => return p.iter().all(|e| bytes(e, to)),
            _ => return false,
        }
        true
    }
    let mut t = vec![];
    if !matches!(e, Ex::Lit(_)) && bytes(&e, &mut t) && t.len() <= m_value::MAX_STRING { Ex::Lit(Val::str(&t)) } else { e }
}
/// Neighbouring constants of one WRITE, *65 too, are one string. It shows where a line is broken after an escape sequence.
fn join_constants(out: &mut Vec<K>, at: usize) {
    fn known(k: &K) -> Option<Vec<u8>> {
        match k {
            K::Write(Io::Text(Ex::Lit(v))) => Some(v.bytes().to_vec()),
            K::Write(Io::Char(Ex::Lit(v))) => v.int().ok().map(|n| vec![n as u8]),
            _ => None,
        }
    }
    let mut to: Vec<K> = vec![];
    for k in out.drain(at..) {
        if let (Some(mut a), Some(b)) = (to.last().and_then(known), known(&k)) {
            if a.len() + b.len() <= m_value::MAX_STRING {
                a.extend(b);
                to.pop();
                to.push(K::Write(Io::Text(Ex::Lit(Val::str(&a)))));
                continue;
            }
        }
        to.push(k);
    }
    out.append(&mut to);
}
fn plain_local(e: &Ex) -> bool { matches!(e, Ex::L(_) | Ex::L1(..) | Ex::LN(..)) }
/// Can evaluating this change a local variable?
pub fn changes(e: &Ex) -> bool {
    match e {
        Ex::Extrinsic(_) | Ex::Fn(F::Increment | F::ZIncrement, _) => true,
        Ex::Fn(_, a) | Ex::FnLate(_, a) => a.iter().any(|a| match a {
            Fa::Omit => false,
            Fa::E(e) => changes(e),
            Fa::V(VRef::L(_, s) | VRef::Ss(_, s) | VRef::G(GRef::Naked(s) | GRef::Full { subs: s, .. })) => s.iter().any(changes),
            Fa::V(VRef::Ind(i)) => i.subs.iter().flatten().any(changes),
            Fa::V(VRef::Slot(_)) => false,
        }),
        Ex::L1(_, e) | Ex::Plus(e) | Ex::Minus(e) | Ex::Not(e) | Ex::Late(e) => changes(e),
        Ex::LN(_, v) | Ex::Cat(v) | Ex::CatLate(v) | Ex::Ss(_, v) => v.iter().any(changes),
        Ex::G(g) => match &**g { GRef::Naked(s) | GRef::Full { subs: s, .. } => s.iter().any(changes) },
        Ex::Bin(_, p) | Ex::BinLate(_, p) | Ex::Logic { ab: p, .. } => changes(&p.0) || changes(&p.1),
        // Made only for expressions with a function call.
        Ex::Scope(..) => true,
        Ex::Retry(p) => changes(&p.0),
        Ex::Match(p, _) => changes(&p.0),
        Ex::Select(v) => v.iter().any(|(a, b)| changes(a) || changes(b)),
        Ex::Ind(i) => i.subs.iter().flatten().any(changes),
        _ => false,
    }
}

/// Arguments that YottaDB's functions take by reference, so a local variable there is read when the function runs. The others
/// are turned into integers on the way.
pub fn by_reference(f: F, i: usize) -> bool {
    let n = match f {
        F::Extract | F::ZExtract | F::ZSubstr | F::Ascii | F::ZAscii | F::Justify | F::ZJustify | F::Qsubscript => 1,
        F::Piece | F::ZPiece | F::Length | F::ZLength | F::Find | F::ZFind | F::Fnumber => 2,
        F::Translate | F::ZTranslate | F::ZDate => 3,
        _ => 0,
    };
    i < n
}

/// Marks the subscripts that have to be read last.
fn late(v: Box<[Ex]>) -> Box<[Ex]> {
    let Some(last) = v.iter().rposition(changes) else { return v };
    v.into_vec().into_iter().enumerate().map(|(i, e)| if i < last && plain_local(&e) { Ex::Late(Box::new(e)) } else { e }).collect()
}

/// Does evaluating this move the naked indicator?
fn touches(e: &Ex) -> bool {
    let any = |v: &[Ex]| v.iter().any(touches);
    match e {
        Ex::G(_) | Ex::Ind(_) | Ex::Select(_) => true,
        Ex::Scope(_, e) => touches(e),
        Ex::Retry(p) => touches(&p.0),
        Ex::Extrinsic(c) => c.args.iter().flatten().any(|a| matches!(a, Act::Val(e) | Act::RefInd(e) if touches(e))),
        Ex::L1(_, e) | Ex::Plus(e) | Ex::Minus(e) | Ex::Not(e) | Ex::Late(e) => touches(e),
        Ex::LN(_, v) | Ex::Cat(v) | Ex::CatLate(v) | Ex::Ss(_, v) => any(v),
        Ex::Bin(_, p) | Ex::BinLate(_, p) | Ex::Logic { ab: p, .. } => touches(&p.0) || touches(&p.1),
        Ex::Match(p, _) => touches(&p.0) || matches!(&p.1, PatIr::Ind(e) if touches(e)),
        Ex::Fn(_, a) | Ex::FnLate(_, a) => a.iter().any(|a| match a {
            Fa::Omit => false,
            Fa::E(e) => touches(e),
            Fa::V(VRef::L(_, s)) => any(s),
            Fa::V(VRef::Ss(..)) => false,
            Fa::V(_) => true,
        }),
        _ => false,
    }
}

fn is_literal(e: &Ex) -> bool { match e { Ex::Lit(_) => true, Ex::Not(e) => is_literal(e), _ => false } }
/// The error in an operand that is skipped, as far as YottaDB looks for it: not in comparisons, functions and local subscripts.
fn raised(e: &Ex) -> Option<m_value::Code> {
    match e {
        Ex::Raise(c) => Some(*c),
        Ex::Plus(e) | Ex::Minus(e) | Ex::Not(e) => raised(e),
        Ex::Bin(op, p) | Ex::BinLate(op, p) => raised(&p.0).or_else(|| if crate::eval::is_relation(*op) && !is_literal(&p.0) { None } else { raised(&p.1) }),
        // The right side of an inner one counts only behind a literal, and then the inner one is an error already.
        Ex::Logic { ab, .. } => raised(&ab.0),
        Ex::Cat(p) | Ex::CatLate(p) => p.iter().find_map(raised),
        Ex::Match(p, _) => raised(&p.0),
        Ex::G(g) => match &**g { GRef::Naked(s) | GRef::Full { subs: s, .. } => s.iter().find_map(raised) },
        _ => None,
    }
}

impl Lower<'_> {
    fn code(&self, src: &[Cmd]) -> Code {
        let mut out = vec![];
        for (i, c) in src.iter().enumerate() {
            let mut body = vec![];
            match self.inline(c) {
                Some(b) if i + 1 == src.len() => body = b,
                _ => self.kind(&c.kind, &mut body),
            }
            if let Some(p) = &c.cond { out.push(K::Unless(self.cond(p), body.len() as u32)) }
            out.append(&mut body);
        }
        out.into()
    }

    /// `X "literal"` at the very end of a routine's line, without even a space after it, runs without a stack level of its
    /// own in YottaDB, unless the text has something in it that needs one.
    fn inline(&self, c: &Cmd) -> Option<Vec<K>> {
        let (Some(line), CmdKind::Xecute(a)) = (self.line, &c.kind) else { return None };
        let [first @ .., Arg::One { cond: None, v: Expr::Lit(text) }] = a.as_slice() else { return None };
        let text = text.bytes();
        if !line.ends_with(&quoted(&text)) || has_indirection(&text) { return None }
        let cmds = m_parse::parse_commands(&text).ok()?;
        if cmds.iter().any(|c| matches!(c.kind, CmdKind::Error(_))) { return None }
        // The compiler drops a command whose condition is a literal false.
        let cmds: Vec<&Cmd> = cmds.iter().filter(|c| !matches!(&c.cond, Some(Expr::Lit(v)) if !v.truth().unwrap_or(true))).collect();
        let fits = |k: &CmdKind| !matches!(k, CmdKind::New(_) | CmdKind::For { .. } | CmdKind::ForInd { .. } | CmdKind::Quit(_)
            | CmdKind::ZGoto { .. } | CmdKind::Goto(_) | CmdKind::Error(_));
        if !cmds.iter().all(|c| fits(&c.kind)) { return None }
        let run = Lower::new(None);
        let mut out = vec![];
        self.xecute(first, &mut out);
        for c in cmds.iter() {
            let mut body = vec![];
            if !matches!(c.kind, CmdKind::DoBlock) { run.kind(&c.kind, &mut body) }
            if let Some(p) = &c.cond { out.push(K::Unless(run.cond(p), body.len() as u32)) }
            out.append(&mut body);
        }
        Some(out)
    }

    fn xecute(&self, a: &[Arg<Expr>], out: &mut Vec<K>) { self.args("XECUTE", a, out, |v, o| o.push(K::Xecute(self.ex(v)))) }

    /// The parser hands over `@x@(1,2)` where a text is wanted as $NAME(@x@(1,2)). What DO calls is no variable's name.
    fn called(&self, e: &Expr) -> Option<Ex> {
        let Expr::Fn("NAME", a) = e else { return None };
        let [FnArg::Var(Var::Ind(ast::Indir { name, subs: Some(s) }))] = a.as_slice() else { return None };
        Some(Ex::Called(Box::new((self.ex(name), self.exs(s)))))
    }

    /// One command per argument, each behind its own postcondition.
    fn args<T>(&self, name: &'static str, a: &[Arg<T>], out: &mut Vec<K>, mut f: impl FnMut(&T, &mut Vec<K>)) {
        for a in a {
            match a {
                Arg::Ind(e) => out.push(K::ArgInd(name, self.called(e).filter(|_| name == "DO").unwrap_or_else(|| self.ex(e)))),
                Arg::One { cond, v } => {
                    let mut body = vec![];
                    f(v, &mut body);
                    if let Some(c) = cond { out.push(K::Unless(self.cond(c), body.len() as u32)) }
                    out.append(&mut body);
                }
            }
        }
    }

    fn kind(&self, k: &CmdKind, out: &mut Vec<K>) {
        match k {
            CmdKind::Error(c) => out.push(K::Raise(*c)),
            CmdKind::Break(v) => out.push(K::Break(boxed(v, |e| self.ex(e)))),
            CmdKind::Close(a) => self.args("CLOSE", a, out, |v, o| o.push(K::Close(self.dev(v)))),
            CmdKind::Open(a) => self.args("OPEN", a, out, |v, o| o.push(K::Open(self.dev(v)))),
            CmdKind::Use(a) => self.args("USE", a, out, |v, o| o.push(K::Use(self.dev(v)))),
            CmdKind::DoBlock => out.push(K::DoBlock),
            CmdKind::Do(a) => self.args("DO", a, out, |v, o| o.push(match v {
                ast::Call { to: ast::EntryRef { label: Some(ast::NameRef::Ind(e)), offset: None, routine: None }, args: None } if self.called(e).is_some() =>
                    K::ArgInd("DO", self.called(e).expect("just looked")),
                v => K::Do(Box::new(self.call(v))),
            })),
            CmdKind::Else => out.push(K::Else),
            CmdKind::For { var, args, body } => {
                out.push(self.for_loop(var.as_ref().map(|v| VRef::L(v.name, self.exs(&v.subs))), args, body));
            }
            // The name is worked out once, before the start value, and holds for all arguments.
            CmdKind::ForInd { var, args, body } => out.push(self.for_loop(Some(VRef::Ind(Box::new(self.ind(var)))), args, body)),
            CmdKind::Goto(a) => self.args("GOTO", a, out, |v, o| o.push(K::Goto(Box::new(self.entry(v))))),
            CmdKind::Halt => out.push(K::Halt),
            CmdKind::Hang(a) => self.args("HANG", a, out, |v, o| o.push(K::Hang(self.ex(v)))),
            CmdKind::If(a) if a.is_empty() => out.push(K::IfTest),
            CmdKind::If(a) => out.push(K::If(boxed(a, |a| match a {
                Arg::One { v, .. } => IfArg::E(self.cond(v)),
                Arg::Ind(e) => IfArg::Ind(self.ex(e)),
            }))),
            CmdKind::Job(a) => self.args("JOB", a, out, |v, o| o.push(K::Job(Box::new(JobIr {
                call: self.call(&v.call),
                params: self.params(&v.params),
                timeout: self.opt(&v.timeout),
            })))),
            CmdKind::Kill(a) => for a in a { self.kill(a, out) },
            CmdKind::KillNode(a) => self.args("ZKILL", a, out, |v, o| o.push(K::KillNode(self.var(v)))),
            CmdKind::Lock(kind, a) if a.is_empty() => out.push(K::LockAll(*kind)),
            CmdKind::Lock(kind, a) => {
                let name = match kind {
                    ast::LockKind::Lock => "LOCK",
                    ast::LockKind::ZAllocate => "ZALLOCATE",
                    ast::LockKind::ZDeallocate => "ZDEALLOCATE",
                };
                self.args(name, a, out, |v, o| o.push(K::Lock(*kind, Box::new(LockIr {
                    op: v.op,
                    names: boxed(&v.names, |n| self.var(n)),
                    timeout: self.opt(&v.timeout),
                }))));
            }
            CmdKind::Merge(a) => self.args("MERGE", a, out, |v, o| o.push(K::Merge(Box::new((self.var(&v.0), self.var(&v.1)))))),
            CmdKind::New(a) if a.is_empty() => out.push(K::NewAll),
            CmdKind::New(a) => for a in a {
                out.push(match a {
                    ast::NewArg::All => K::NewAll,
                    ast::NewArg::Except(n) => K::NewExcept(self.names(n)),
                    ast::NewArg::Name(s) => K::New(*s),
                    ast::NewArg::Special(n) => special(n, K::NewSv),
                    ast::NewArg::Ind(e) => K::ArgInd("NEW", self.ex(e)),
                })
            },
            CmdKind::Quit(None) => out.push(K::Quit),
            CmdKind::Quit(Some(e)) => out.push(K::QuitV(self.ex(e))),
            CmdKind::Read(a) => self.args("READ", a, out, |v, o| o.push(self.io(v))),
            CmdKind::Write(a) => {
                let at = out.len();
                self.args("WRITE", a, out, |v, o| match v { ast::IoArg::Text(e) => self.write_text(e, o), v => o.push(self.io(v)) });
                join_constants(out, at);
            }
            CmdKind::Set(a) => self.args("SET", a, out, |v, o| o.push(self.set(v))),
            CmdKind::TCommit => out.push(K::TCommit),
            CmdKind::TRestart => out.push(K::TRestart),
            CmdKind::TRollback(e) => out.push(K::TRollback(self.opt(e))),
            CmdKind::TStart { restart, params } => out.push(K::TStart(Box::new(TsIr {
                restart: match restart {
                    ast::TRestartVars::NoRestart => TsVars::NoRestart,
                    ast::TRestartVars::None => TsVars::Names(Box::new([])),
                    ast::TRestartVars::All => TsVars::All,
                    ast::TRestartVars::Names(n) => TsVars::Names(self.names(n)),
                },
                params: self.params(params),
            }))),
            CmdKind::View(v) => out.push(K::View(boxed(v, |a| self.exs(a)))),
            CmdKind::Xecute(a) => self.xecute(a, out),
            CmdKind::Z(name, a) if a.is_empty() => out.push(K::Z(name, Box::new([]))),
            CmdKind::Z(name, a) => self.args(name, a, out, |v, o| o.push(K::Z(name, boxed(v, |p| match p {
                None => Fa::Omit,
                Some(Expr::Var(v)) => Fa::V(self.var(v)),
                Some(e) => Fa::E(self.ex(e)),
            })))),
            CmdKind::ZGoto { level, to } => out.push(K::ZGoto(Box::new((self.opt(level), to.as_ref().map(|t| self.entry(t)))))),
            CmdKind::ZWrite(a) => out.push(K::ZWrite(boxed(a, |a| match a {
                ast::ZwrArg::All => ZwrIr::All,
                ast::ZwrArg::Var(v) => ZwrIr::Var(self.var(v)),
                ast::ZwrArg::Pattern(p) => ZwrIr::Pattern(p.clone()),
                ast::ZwrArg::Ind(e) => ZwrIr::Ind(self.ex(e)),
            }))),
        }
    }

    fn for_loop(&self, var: Option<VRef>, args: &[ast::ForArg], body: &[Cmd]) -> K {
        let args = boxed(args, |a| match a {
            ast::ForArg::Once(e) => ForArg::Once(self.ex(e)),
            ast::ForArg::Step { from, by, to } => ForArg::Step { from: self.ex(from), by: self.ex(by), to: self.opt(to) },
        });
        K::For(Rc::new(ForIr { var, args, body: self.code(body) }))
    }

    fn kill(&self, a: &ast::KillArg, out: &mut Vec<K>) {
        match a {
            ast::KillArg::All => out.push(K::KillAll),
            ast::KillArg::Except(n) => out.push(K::KillExcept(self.names(n))),
            ast::KillArg::Ind(e) => out.push(K::ArgInd("KILL", self.ex(e))),
            ast::KillArg::One { cond, v } => {
                if let Some(c) = cond { out.push(K::Unless(self.cond(c), 1)) }
                out.push(K::Kill(self.var(v)));
            }
        }
    }

    fn set(&self, a: &ast::SetArg) -> K {
        let k = self.plain_set(a);
        let appends = appended(&k).is_some_and(|(s, subs, p)| {
            let (Ex::Cat(p) | Ex::CatLate(p)) = p else { return false };
            match &p[0] {
                Ex::L(v) => *v == s && subs.is_empty(),
                Ex::L1(v, e) => *v == s && same_plain(subs, std::slice::from_ref(e)),
                Ex::LN(v, e) => *v == s && same_plain(subs, e),
                _ => false,
            }
        });
        if appends { K::Append(Box::new(k)) } else { k }
    }
    fn plain_set(&self, a: &ast::SetArg) -> K {
        let from = self.ex(&a.from);
        if let [ast::Target::Var(Var::L(v))] = a.to.as_slice() {
            match v.subs.as_slice() {
                [] => return K::SetL(v.name, from),
                [s] => return K::SetL1(v.name, Box::new((self.ex(s), from))),
                _ => {}
            }
        }
        let to = boxed(&a.to, |t| match t {
            ast::Target::Var(v) => Tgt::Var(self.target(v)),
            ast::Target::Piece { v, delim, from, to, z } => {
                Tgt::Piece { v: self.target(v), delim: self.ex(delim), from: self.opt(from), to: self.opt(to), z: *z }
            }
            ast::Target::Extract { v, from, to, z } => Tgt::Extract { v: self.target(v), from: self.opt(from), to: self.opt(to), z: *z },
            ast::Target::Special(n) => Sv::by_name(n).map_or(Tgt::Sv(Sv::Test), Tgt::Sv),
            ast::Target::Ind(e) => Tgt::Ind(self.ex(e)),
        });
        K::Set(Box::new(SetIr { to, from }))
    }

    /// WRITE of a concatenation writes its parts one after the other, which shows when a later part fails or changes a variable.
    fn write_text(&self, e: &Expr, out: &mut Vec<K>) {
        let mut parts = vec![];
        cat_parts(e, &mut parts);
        if parts.len() > 1 {
            if let Some((n, parts)) = together(parts.iter().map(|e| self.part(e)).collect()) { return out.push(K::Write(Io::Parts(n, parts))) }
        }
        out.extend(parts.iter().map(|e| K::Write(Io::Text(constant(self.ex(e))))));
    }
    fn io(&self, a: &ast::IoArg) -> K {
        K::Write(match a {
            ast::IoArg::NewLine => Io::Line,
            ast::IoArg::Page => Io::Page,
            ast::IoArg::Tab(e) => Io::Tab(self.ex(e)),
            ast::IoArg::Char(e) => Io::Char(self.ex(e)),
            ast::IoArg::Control(n, a) => Io::Control(n.clone(), self.exs(a)),
            ast::IoArg::Text(e) => Io::Text(self.ex(e)),
            ast::IoArg::Var { v, star, count, timeout } => {
                return K::Read(Box::new(ReadIr { v: self.var(v), star: *star, count: self.opt(count), timeout: self.opt(timeout) }))
            }
        })
    }

    fn dev(&self, d: &ast::DevArg) -> Box<DevIr> {
        Box::new(DevIr { dev: self.ex(&d.dev), params: self.params(&d.params), timeout: self.opt(&d.timeout), mnemonic: self.opt(&d.mnemonic) })
    }
    fn params(&self, p: &[ast::DevParam]) -> Box<[ParIr]> { boxed(p, |p| ParIr { key: p.key.clone(), val: self.opt(&p.val) }) }

    fn names(&self, n: &[ast::LocalName]) -> Box<[NameArg]> {
        boxed(n, |n| match n {
            ast::LocalName::Name(s) => NameArg::Name(*s),
            ast::LocalName::Ind(e) => NameArg::Ind(self.ex(e)),
        })
    }

    fn entry(&self, e: &ast::EntryRef) -> Entry { Entry { label: self.name(&e.label), off: self.opt(&e.offset), rtn: self.name(&e.routine), fixed: self.line.is_some() } }
    fn name(&self, n: &Option<ast::NameRef>) -> NameIr {
        match n {
            None => NameIr::None,
            Some(ast::NameRef::Name(s)) => NameIr::Name(*s),
            Some(ast::NameRef::Ind(e)) => NameIr::Ind(self.ex(e)),
        }
    }
    fn call(&self, c: &ast::Call) -> CallIr {
        let args = c.args.as_ref().map(|a| boxed(a, |a| match a {
            ast::Actual::Omitted => Act::Omit,
            ast::Actual::ByRef(v) => Act::Ref(v.name),
            // Only a name without subscripts will do, which YottaDB finds out when the call runs.
            ast::Actual::ByRefInd(i) if i.subs.is_some() => Act::Val(Ex::Raise(crate::codes::INDEXTRACHARS)),
            ast::Actual::ByRefInd(i) => Act::RefInd(self.ex(&i.name)),
            ast::Actual::Value(e) => Act::Val(self.ex(e)),
        }));
        let late = args.iter().flat_map(|a| a.iter()).any(|a| matches!(a, Act::Val(e) if changes(e)));
        let to = self.entry(&c.to);
        let near = self.line.is_some() && matches!((&to.label, &to.rtn), (NameIr::Name(_), NameIr::None));
        CallIr { to, args, late, near, memo: RefCell::new(None) }
    }

    fn var(&self, v: &Var) -> VRef {
        match self.target(v) {
            VRef::L(n, s) => VRef::L(n, late(s)),
            VRef::G(GRef::Naked(s)) => VRef::G(GRef::Naked(late(s))),
            VRef::G(GRef::Full { name, subs, env }) => VRef::G(GRef::Full { name, subs: late(subs), env }),
            v => v,
        }
    }
    /// SET reads the subscripts of its targets in turn.
    fn target(&self, v: &Var) -> VRef {
        match v {
            Var::L(l) => VRef::L(l.name, self.exs(&l.subs)),
            Var::G(g) => VRef::G(self.gref(g)),
            Var::Ssvn(n, s) => VRef::Ss(n, self.exs(s)),
            Var::Ind(i) => VRef::Ind(Box::new(self.ind(i))),
        }
    }
    fn gref(&self, g: &ast::Gvn) -> GRef {
        match g {
            ast::Gvn::Full { name, subs, env } => {
                GRef::Full { name: Rc::from(m_parse::sym_bytes(*name)), subs: self.exs(subs), env: self.exs(env) }
            }
            ast::Gvn::Naked(s) => GRef::Naked(self.exs(s)),
        }
    }
    fn ind(&self, i: &ast::Indir) -> IndRef {
        IndRef { name: self.ex(&i.name), subs: i.subs.as_ref().map(|s| late(self.exs(s))), memo: RefCell::new(None) }
    }

    fn opt(&self, e: &Option<Expr>) -> Option<Ex> { e.as_ref().map(|e| self.ex(e)) }
    fn exs(&self, v: &[Expr]) -> Box<[Ex]> { boxed(v, |e| self.ex(e)) }

    /// A condition. One that is only a literal never raises an error: a number that is too big is simply true.
    fn cond(&self, e: &Expr) -> Ex {
        match self.ex(e) {
            Ex::Lit(v) => Ex::Lit(Val::Int(v.truth().unwrap_or(true) as i64)),
            e => e,
        }
    }
    fn ex(&self, e: &Expr) -> Ex {
        let mut x = self.part(e);
        match plan(&x) {
            Plan::Rearranged => rearrange(&mut x),
            Plan::RearrangedAfterError if !self.second.replace(true) => {
                let mut y = self.part(e);
                self.second.set(false);
                rearrange(&mut y);
                x = Ex::Retry(Box::new((x, y)));
            }
            _ => {}
        }
        x
    }
    /// An operand: part of a larger expression.
    fn part(&self, e: &Expr) -> Ex {
        match e {
            Expr::Lit(v) => Ex::Lit(v.clone()),
            Expr::Var(v) => match &**v {
                Var::L(l) => self.local(l.name, &l.subs),
                Var::G(_) => match self.var(v) { VRef::G(g) => Ex::G(Box::new(g)), _ => Ex::Raise(crate::codes::VAREXPECTED) },
                Var::Ssvn(n, s) => Ex::Ss(n, self.exs(s)),
                Var::Ind(i) => Ex::Ind(Box::new(self.ind(i))),
            },
            Expr::Special(n) => special_ex(n),
            Expr::Fn("", _) => Ex::Raise(e.raises().unwrap_or(crate::codes::EXPR)),
            // Parentheses around the start of a WRITE item: they only keep it from being written piece by piece.
            Expr::Fn("(", a) if matches!(a.as_slice(), [ast::FnArg::Value(_)]) => { let [ast::FnArg::Value(e)] = a.as_slice() else { unreachable!() }; self.ex(e) }
            Expr::Fn(n, a) => self.func(n, a),
            Expr::Select(v) => Ex::Select(boxed(v, |(a, b)| (self.cond(a), self.ex(b)))),
            Expr::Text(e) => Ex::Text(Box::new(self.entry(e))),
            Expr::Extrinsic(c) => Ex::Extrinsic(Box::new(self.call(c))),
            Expr::External(n, _) => Ex::External(n.clone()),
            Expr::Un(op, e) => self.unary(*op, e),
            Expr::Bin(op, a, b) => self.binary(*op, a, b),
            Expr::Match { v, pat, not } => {
                let p = match pat {
                    ast::PatRef::Fixed(p) if p.has_unknown() => PatIr::Odd(p.clone()),
                    ast::PatRef::Fixed(p) => PatIr::Fixed(p.clone()),
                    ast::PatRef::Ind(e) => PatIr::Ind(self.ex(e)),
                };
                Ex::Match(Box::new((self.part(v), p)), *not)
            }
        }
    }
    fn local(&self, name: Sym, subs: &[Expr]) -> Ex {
        match subs {
            [] => Ex::L(name),
            [s] => Ex::L1(name, Box::new(self.ex(s))),
            s => Ex::LN(name, late(self.exs(s))),
        }
    }
    fn unary(&self, op: UnOp, e: &Expr) -> Ex {
        let x = self.part(e);
        if let (Ex::Lit(v), true) = (&x, op != UnOp::Not) {
            if let Ok(n) = v.num() { return Ex::Lit(Val::from(if op == UnOp::Minus { n.neg() } else { n })) }
        }
        let x = Box::new(x);
        match op { UnOp::Plus => Ex::Plus(x), UnOp::Minus => Ex::Minus(x), UnOp::Not => Ex::Not(x) }
    }

    fn binary(&self, op: BinOp, a: &Expr, b: &Expr) -> Ex {
        use BinOp::*;
        if op == Cat { return self.concat(a, b) }
        let ab = (self.part(a), self.part(b));
        // With a literal on the left YottaDB decides at once, and still runs into what is wrong on the right.
        if matches!(op, And | AndIf | NotAnd | Or | OrIf | NotOr) && is_literal(&ab.0) { if let Some(c) = raised(&ab.1) { return Ex::Raise(c) } }
        let logic = |and, not, ab: (Ex, Ex)| Ex::Logic { and, not, touch: touches(&ab.1), early: Box::new([]), ab: Box::new(ab) };
        match op {
            And | AndIf => logic(true, false, ab),
            NotAnd => logic(true, true, ab),
            Or | OrIf => logic(false, false, ab),
            NotOr => logic(false, true, ab),
            _ if plain_local(&ab.0) && changes(&ab.1) => Ex::BinLate(op, Box::new(ab)),
            _ => Ex::Bin(op, Box::new(ab)),
        }
    }
    /// `A_B_C` becomes one operation.
    fn concat(&self, a: &Expr, b: &Expr) -> Ex {
        let (mut rest, mut parts) = (a, vec![self.part(b)]);
        while let Expr::Bin(BinOp::Cat, x, y) = rest {
            parts.push(self.part(y));
            rest = x;
        }
        parts.push(self.part(rest));
        parts.reverse();
        if let Some(t) = parts.iter().map(|p| if let Ex::Lit(v) = p { Some(v.bytes()) } else { None }).collect::<Option<Vec<_>>>() {
            let t = t.concat();
            if t.len() <= m_value::MAX_STRING { return Ex::Lit(Val::str(&t)) }
        }
        if parts.iter().any(plain_local) && parts.iter().any(changes) {
            return Ex::CatLate(parts.into());
        }
        Ex::Cat(parts.into())
    }

    fn func(&self, name: &'static str, a: &[FnArg]) -> Ex {
        let Some(f) = F::by_name(name) else { return raise_unknown() };
        let args = boxed(a, |a| match a {
            FnArg::Omitted => Fa::Omit,
            FnArg::Value(e) => Fa::E(self.ex(e)),
            FnArg::Var(v) => Fa::V(self.var(v)),
        });
        let last = args.iter().rposition(|a| matches!(a, Fa::E(e) if changes(e))).unwrap_or(0);
        if args[..last].iter().enumerate().any(|(i, a)| matches!(a, Fa::E(e) if plain_local(e)) && by_reference(f, i)) {
            return Ex::FnLate(f, args);
        }
        Ex::Fn(f, args)
    }
}

/// The text as a literal in the source.
fn quoted(t: &[u8]) -> Vec<u8> {
    let mut v = vec![b'"'];
    for c in t { if *c == b'"' { v.push(b'"') } v.push(*c) }
    v.push(b'"');
    v
}

/// An `@` outside of quotes.
fn has_indirection(t: &[u8]) -> bool { t.split(|c| *c == b'"').step_by(2).any(|p| p.contains(&b'@')) }

/// A function the parser knows and the interpreter does not: an error when it is reached.
fn raise_unknown() -> Ex { Ex::Fn(F::ZSyslog, Box::new([Fa::Omit])) }
fn special_ex(n: &str) -> Ex { Sv::by_name(n).map_or_else(raise_unknown, Ex::Sv) }
fn special(n: &str, k: impl Fn(Sv) -> K) -> K { Sv::by_name(n).map_or(K::Raise(crate::codes::INVSVN), k) }
