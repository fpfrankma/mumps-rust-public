//! A compact text form of the syntax tree, for people who debug the parser or the interpreter. One line per source line:
//! `3 LAB(A,B) ..  (set A (+ B 1)) (write:(= A 1) ! "x")`

use crate::ast::*;
use crate::intern::sym_bytes;
use m_value::pattern::{PatItem, Pattern};
use m_value::Val;
use std::fmt::Write;

pub fn tree(r: &Routine) -> String {
    let mut o = String::new();
    for (n, l) in r.lines.iter().enumerate() {
        let _ = write!(o, "{} ", n + 1);
        if let Some(s) = l.label { o += &sym(s) }
        if let Some(f) = &l.formals { let _ = write!(o, "({})", join(f, ",", |s| sym(*s))); }
        o += &".".repeat(l.level as usize);
        for c in l.cmds.iter() { let _ = write!(o, " {}", cmd(c)); }
        o.push('\n');
    }
    o
}

fn join<T>(v: &[T], sep: &str, f: impl Fn(&T) -> String) -> String { v.iter().map(f).collect::<Vec<_>>().join(sep) }
/// `(head a b c)`
fn group(head: &str, parts: impl IntoIterator<Item = String>) -> String {
    let mut o = format!("({head}");
    for p in parts { if !p.is_empty() { let _ = write!(o, " {p}"); } }
    o + ")"
}
fn sym(s: Sym) -> String { String::from_utf8_lossy(sym_bytes(s)).into_owned() }
fn text(b: &[u8]) -> String { format!("\"{}\"", b.escape_ascii()) }
fn opt(e: &Option<Expr>, mark: &str) -> String { e.as_ref().map_or(String::new(), |e| format!("{mark}{}", expr(e))) }
fn exprs(v: &[Expr]) -> String { join(v, " ", expr) }

pub fn cmd(c: &Cmd) -> String {
    let k = kind(&c.kind);
    let Some(p) = &c.cond else { return k };
    let at = k.find([' ', ')']).unwrap_or(k.len());
    format!("{}:{}{}", &k[..at], expr(p), &k[at..])
}

fn args<T>(head: &str, v: &[Arg<T>], f: impl Fn(&T) -> String) -> String {
    group(head, v.iter().map(|a| match a {
        Arg::Ind(e) => format!("@@{}", expr(e)),
        Arg::One { cond, v } => f(v) + &opt(cond, ":"),
    }))
}

pub fn kind(k: &CmdKind) -> String {
    use CmdKind::*;
    match k {
        Error(c) => group("ERROR", [c.name.to_string()]),
        Break(v) => group("break", v.iter().map(expr)),
        Close(a) => args("close", a, device),
        DoBlock => "(do)".into(),
        Do(a) => args("do", a, call),
        Else => "(else)".into(),
        For { var, args, body } => for_loop(var.as_ref().map(local), args, body),
        ForInd { var, args, body } => for_loop(Some(indirect(var)), args, body),
        Goto(a) => args("goto", a, entry),
        Halt => "(halt)".into(),
        Hang(a) => args("hang", a, expr),
        If(a) => args("if", a, expr),
        Job(a) => args("job", a, |j| call(&j.call) + &params(&j.params) + &opt(&j.timeout, "::")),
        Kill(a) => group("kill", a.iter().map(|a| match a {
            KillArg::All => "*all*".into(),
            KillArg::Except(n) => names(n),
            KillArg::One { cond, v } => var(v) + &opt(cond, ":"),
            KillArg::Ind(e) => format!("@@{}", expr(e)),
        })),
        KillNode(a) => args("zkill", a, var),
        Lock(k, a) => args(match k { LockKind::Lock => "lock", LockKind::ZAllocate => "zallocate", LockKind::ZDeallocate => "zdeallocate" }, a, |l| {
            let op = match l.op { LockOp::Replace => "", LockOp::Plus => "+", LockOp::Minus => "-" };
            format!("{op}[{}]{}", join(&l.names, " ", var), opt(&l.timeout, ":"))
        }),
        Merge(a) => args("merge", a, |(a, b)| format!("{}={}", var(a), var(b))),
        New(a) => group("new", a.iter().map(|a| match a {
            NewArg::All => "*all*".into(),
            NewArg::Except(n) => names(n),
            NewArg::Name(s) => sym(*s),
            NewArg::Special(n) => format!("${n}"),
            NewArg::Ind(e) => format!("@@{}", expr(e)),
        })),
        Open(a) => args("open", a, device),
        Quit(e) => group("quit", [opt(e, "")]),
        Read(a) => args("read", a, io),
        Set(a) => args("set", a, |s| format!("{} {}", join(&s.to, ",", target), expr(&s.from))),
        TCommit => "(tcommit)".into(),
        TRestart => "(trestart)".into(),
        TRollback(e) => group("trollback", [opt(e, "")]),
        TStart { restart, params: p } => group("tstart", [match restart {
            TRestartVars::NoRestart => String::new(),
            TRestartVars::None => "()".into(),
            TRestartVars::All => "*".into(),
            TRestartVars::Names(n) => names(n),
        }, params(p)]),
        Use(a) => args("use", a, device),
        View(v) => group("view", v.iter().map(|v| join(v, ":", expr))),
        Write(a) => args("write", a, io),
        Xecute(a) => args("xecute", a, expr),
        Z(n, a) => args(&n.to_ascii_lowercase(), a, |v| join(v, ":", |e| opt(e, ""))),
        ZGoto { level, to } => group("zgoto", [opt(level, ""), to.as_ref().map_or(String::new(), entry)]),
        ZWrite(a) => group("zwrite", a.iter().map(|a| match a {
            ZwrArg::All => "*all*".into(),
            ZwrArg::Var(v) => var(v),
            ZwrArg::Pattern(p) => format!("<{}>", String::from_utf8_lossy(p)),
            ZwrArg::Ind(e) => format!("@@{}", expr(e)),
        })),
    }
}

fn for_loop(var: Option<String>, args: &[ForArg], body: &[Cmd]) -> String {
    let head = var.map(|v| format!("{v}={}", join(args, ",", for_arg))).unwrap_or_default();
    group("for", [head].into_iter().chain(body.iter().map(cmd)))
}
fn for_arg(a: &ForArg) -> String {
    match a {
        ForArg::Once(e) => expr(e),
        ForArg::Step { from, by, to } => format!("{}:{}{}", expr(from), expr(by), opt(to, ":")),
    }
}
fn names(n: &[LocalName]) -> String {
    format!("({})", join(n, " ", |n| match n { LocalName::Name(s) => sym(*s), LocalName::Ind(e) => format!("@{}", expr(e)) }))
}
fn params(p: &[DevParam]) -> String {
    if p.is_empty() { return String::new() }
    format!(":({})", join(p, ":", |p| {
        let key = p.key.as_ref().map(|k| String::from_utf8_lossy(k).into_owned());
        key.unwrap_or_default() + &opt(&p.val, "=")
    }))
}
fn device(d: &DevArg) -> String { expr(&d.dev) + &params(&d.params) + &opt(&d.timeout, "::") + &opt(&d.mnemonic, ":::") }
fn io(a: &IoArg) -> String {
    match a {
        IoArg::NewLine => "!".into(),
        IoArg::Page => "#".into(),
        IoArg::Tab(e) => format!("?{}", expr(e)),
        IoArg::Char(e) => format!("*{}", expr(e)),
        IoArg::Control(n, a) => format!("/{}({})", String::from_utf8_lossy(n), exprs(a)),
        IoArg::Text(e) => expr(e),
        IoArg::Var { v, star, count, timeout } => {
            format!("{}[{}]{}{}", if *star { "*" } else { "" }, var(v), opt(count, "#"), opt(timeout, ":"))
        }
    }
}
fn target(t: &Target) -> String {
    match t {
        Target::Var(v) => var(v),
        Target::Piece { v, delim, from, to, z } => {
            let name = if *z { "$zpiece" } else { "$piece" };
            group(name, [var(v), expr(delim), opt(from, ""), opt(to, "")])
        }
        Target::Extract { v, from, to, z } => group(if *z { "$zextract" } else { "$extract" }, [var(v), opt(from, ""), opt(to, "")]),
        Target::Special(n) => format!("${n}"),
        Target::Ind(e) => format!("@{}", expr(e)),
    }
}

fn name_ref(n: &Option<NameRef>) -> String {
    match n { None => String::new(), Some(NameRef::Name(s)) => sym(*s), Some(NameRef::Ind(e)) => format!("@{}", expr(e)) }
}
fn entry(e: &EntryRef) -> String {
    let routine = if e.routine.is_some() { format!("^{}", name_ref(&e.routine)) } else { String::new() };
    name_ref(&e.label) + &opt(&e.offset, "+") + &routine
}
fn actuals(a: &[Actual]) -> String {
    join(a, " ", |a| match a {
        Actual::Omitted => "_".into(),
        Actual::ByRef(v) => format!(".{}", local(v)),
        Actual::ByRefInd(i) => format!(".{}", indirect(i)),
        Actual::Value(e) => expr(e),
    })
}
fn call(c: &Call) -> String { entry(&c.to) + &c.args.as_ref().map_or(String::new(), |a| format!("({})", actuals(a))) }

fn local(v: &Lvn) -> String { sym(v.name) + &subs(&v.subs) }
fn subs(s: &[Expr]) -> String { if s.is_empty() { String::new() } else { format!("({})", exprs(s)) } }
pub fn var(v: &Var) -> String {
    match v {
        Var::L(v) => local(v),
        Var::G(Gvn::Naked(s)) => format!("^{}", subs(s)),
        Var::G(Gvn::Full { name, subs: s, env }) => {
            let env = if env.is_empty() { String::new() } else { format!("|{}|", exprs(env)) };
            format!("^{env}{}{}", sym(*name), subs(s))
        }
        Var::Ssvn(n, s) => format!("^${n}{}", subs(s)),
        Var::Ind(i) => indirect(i),
    }
}
fn indirect(i: &Indir) -> String {
    format!("@{}{}", expr(&i.name), i.subs.as_ref().map_or(String::new(), |s| format!("@{}", subs(s))))
}

pub fn expr(e: &Expr) -> String {
    if let Some(c) = e.raises() { return group("RAISE", [c.name.to_string()]) }
    match e {
        Expr::Lit(Val::Str(s)) => text(s),
        Expr::Lit(v) => String::from_utf8_lossy(&v.bytes()).into_owned(),
        Expr::Var(v) => var(v),
        Expr::Special(n) => format!("${n}"),
        Expr::Fn("(", a) => group("whole", a.iter().map(|a| if let FnArg::Value(e) = a { expr(e) } else { "_".into() })),
        Expr::Fn(n, a) => group(&format!("${}", n.to_ascii_lowercase()), a.iter().map(|a| match a {
            FnArg::Omitted => "_".into(),
            FnArg::Value(e) => expr(e),
            FnArg::Var(v) => format!("&{}", var(v)),
        })),
        Expr::Select(v) => group("$select", v.iter().map(|(a, b)| format!("{}:{}", expr(a), expr(b)))),
        Expr::Text(e) => group("$text", [entry(e)]),
        Expr::Extrinsic(c) => format!("$${}", call(c)),
        Expr::External(n, a) => format!("$&{}({})", String::from_utf8_lossy(n), actuals(a)),
        Expr::Un(op, e) => group(match op { UnOp::Plus => "+", UnOp::Minus => "-", UnOp::Not => "'" }, [expr(e)]),
        Expr::Bin(op, a, b) => group(sign(*op), [expr(a), expr(b)]),
        Expr::Match { v, pat, not } => {
            let p = match pat { PatRef::Fixed(p) => pattern(p), PatRef::Ind(e) => format!("@{}", expr(e)) };
            group(if *not { "'?" } else { "?" }, [expr(v), p])
        }
    }
}
fn sign(op: BinOp) -> &'static str {
    use BinOp::*;
    match op {
        Add => "+", Sub => "-", Mul => "*", Div => "/", IntDiv => "\\", Mod => "#", Pow => "**", Cat => "_", Eq => "=", Lt => "<",
        Gt => ">", Follows => "]", Contains => "[", SortsAfter => "]]", And => "&", Or => "!", AndIf => "&&", OrIf => "!!",
        NotEq => "'=", NotLt => "'<", NotGt => "'>", NotFollows => "']", NotContains => "'[", NotSortsAfter => "']]", NotAnd => "'&",
        NotOr => "'!",
    }
}
fn pattern(p: &Pattern) -> String {
    join(&p.0, "", |(min, max, item)| {
        let times = match max { Some(m) if m == min => min.to_string(), Some(m) => format!("{min}.{m}"), None => format!("{min}.") };
        times + &match item {
            PatItem::Class { codes, not } => format!("{}{}", if *not { "'" } else { "" }, String::from_utf8_lossy(codes)),
            PatItem::Lit(s) => text(s),
            PatItem::Alt(v) => format!("({})", join(v, ",", pattern)),
        }
    })
}
