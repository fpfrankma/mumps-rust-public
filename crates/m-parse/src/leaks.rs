//! Variables that a subroutine changes although it never NEWed them, so that whoever calls it finds them changed.
//!
//! Every label is looked at with all it calls, jumps to or falls into within its routine. A variable counts as safe where a
//! NEW or a parameter list has it, also one of a caller: a helper may set what its callers have NEWed. So what remains are
//! the changes that leave the routine, through a label that nobody in the routine calls or that another routine calls.
//!
//! A NEW under a condition counts for the rest of its line only: the lines below may run without it. What the check does not
//! see: indirection, XECUTE, and what other routines do to variables, also to those that are passed to them by reference.

use crate::ast::*;
use crate::intern::intern as sym;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// `line` is an index into the routine's lines, `col` the byte where the command begins.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Place { pub line: usize, pub col: u32 }

#[derive(PartialEq, Eq, Debug)]
pub struct Leak { pub name: Sym, pub at: Place, /// The labels through which the change leaves the routine.
    pub through: Vec<Sym> }

#[derive(Clone, Copy, PartialEq, Eq)]
enum By { New, Formal }

/// What is safe at some point of a subroutine.
#[derive(Clone, Default)]
struct Safe { names: BTreeMap<Sym, By>, /// After `NEW` or `NEW (A,B)`: all but these.
    all_but: Option<BTreeSet<Sym>> }

impl Safe {
    fn by(&self, n: Sym) -> Option<By> {
        self.names.get(&n).copied().or(self.all_but.as_ref().filter(|b| !b.contains(&n)).map(|_| By::New))
    }
    fn all_but(&mut self, but: BTreeSet<Sym>) {
        let but = but.into_iter().filter(|n| self.by(*n) != Some(By::New)).collect();
        // A parameter that is NEWed as well no longer stands for the caller's variable.
        self.names.retain(|n, by| *by == By::New || BTreeSet::contains(&but, n));
        self.all_but = Some(but);
    }
}

/// The lines from one label to the next, and what is known about them so far.
#[derive(Default)]
struct Part {
    label: Option<Sym>,
    from: usize,
    to: usize,
    formals: Vec<Sym>,
    /// Named in a comment `;ZEXCEPT: A,B`, the VA's way to say that it is meant.
    meant: HashSet<Sym>,
    leaks: BTreeMap<(Sym, usize), Place>,
    /// Parameters it changes: a caller that passes a variable by reference finds that one changed.
    changed: BTreeSet<Sym>,
}

/// The labels of other routines that `r` calls: routine and label, the latter missing for the first line.
pub fn calls_out(r: &Routine) -> HashSet<(Sym, Option<Sym>)> {
    let mut out = HashSet::new();
    let mut note = |to: &EntryRef| if let Some(NameRef::Name(n)) = &to.routine { if *n != r.name { out.insert((*n, label_of(to))); } };
    for l in &r.lines { each_call(&l.cmds, &mut |to, _, _| note(to)) }
    out
}

/// `called` says which labels other routines call, `None` standing for the first line.
pub fn leaks(r: &Routine, called: &HashSet<Option<Sym>>) -> Vec<Leak> {
    let mut parts = split(r);
    // Everything only grows, so this ends.
    loop {
        let mut more = false;
        for me in 0..parts.len() {
            let mut w = Walk { r, parts: &parts, me, leaks: BTreeMap::new(), changed: BTreeSet::new() };
            w.go();
            let (leaks, changed) = (w.leaks, w.changed);
            if leaks.len() > parts[me].leaks.len() || changed.len() > parts[me].changed.len() {
                (parts[me].leaks, parts[me].changed) = (leaks, changed);
                more = true;
            }
        }
        if !more { break }
    }
    let ways_in = ways_in(r, &parts, called);
    let mut found: BTreeMap<(Place, Sym), Vec<Sym>> = BTreeMap::new();
    for (i, p) in parts.iter().enumerate() {
        if !ways_in[i] { continue }
        for ((name, _), at) in &p.leaks { found.entry((*at, *name)).or_default().push(p.label.unwrap_or(r.name)) }
    }
    found.into_iter().map(|((at, name), through)| Leak { name, at, through }).collect()
}

/// Through which labels is the routine entered? Through the first line and what others call. Of the rest those that nobody
/// calls, and one of each group that only calls itself.
fn ways_in(r: &Routine, parts: &[Part], called: &HashSet<Option<Sym>>) -> Vec<bool> {
    let leads_to: Vec<HashSet<usize>> = parts.iter().enumerate().map(|(i, p)| {
        let mut to = HashSet::new();
        for l in &r.lines[p.from..p.to] { each_call(&l.cmds, &mut |c, _, _| to.extend(target(r, parts, c).filter(|t| *t != i))) }
        if i + 1 < parts.len() && falls_through(&r.lines[p.from..p.to]) { to.insert(i + 1); }
        to
    }).collect();
    // A job has variables of its own, so what JOB starts changes nobody's.
    let mut jobs = HashSet::new();
    for l in &r.lines { each_job(&l.cmds, &mut |c| jobs.extend(target(r, parts, c))) }
    let within = |i| jobs.contains(&i) || leads_to.iter().any(|t| t.contains(&i));
    let mut ways: Vec<bool> = (0..parts.len()).map(|i| i == 0 || called.contains(&parts[i].label) || !within(i)).collect();
    let mut seen = vec![false; parts.len()];
    let mut reach = |from: usize| {
        let mut next = vec![from];
        while let Some(i) = next.pop() { if !std::mem::replace(&mut seen[i], true) { next.extend(&leads_to[i]) } }
        seen.clone()
    };
    let mut reached = vec![false; parts.len()];
    for i in 0..parts.len() { if ways[i] || jobs.contains(&i) { reached = reach(i) } }
    for i in 0..parts.len() { if !reached[i] { ways[i] = true; reached = reach(i) } }
    ways
}

fn split(r: &Routine) -> Vec<Part> {
    let mut parts: Vec<Part> = vec![];
    for (i, l) in r.lines.iter().enumerate() {
        if i == 0 || l.label.is_some() {
            if let Some(p) = parts.last_mut() { p.to = i }
            parts.push(Part { label: l.label, from: i, to: r.lines.len(), formals: l.formals.clone().unwrap_or_default(), ..Part::default() });
        }
        if let (Some(p), Some(text)) = (parts.last_mut(), r.src.get(i)) { p.meant.extend(meant(text)) }
    }
    parts
}

/// The names in `;ZEXCEPT: A,B - why`.
fn meant(line: &[u8]) -> Vec<Sym> {
    const WORD: &[u8] = b"ZEXCEPT:";
    let Some(at) = line.windows(WORD.len()).position(|w| w.eq_ignore_ascii_case(WORD)) else { return vec![] };
    if !line[..at].contains(&b';') { return vec![] }
    let mut out = vec![];
    for word in line[at + WORD.len()..].split(|c| *c == b',') {
        let word = word.trim_ascii();
        let n = word.iter().enumerate().take_while(|(i, c)| c.is_ascii_alphanumeric() || (*i == 0 && **c == b'%')).count();
        if n > 0 { out.push(sym(&word[..n])) }
        if n < word.len() { break }
    }
    out
}

fn label_of(to: &EntryRef) -> Option<Sym> { match &to.label { Some(NameRef::Name(n)) => Some(*n), _ => None } }
/// Where a call within the routine leads.
fn target(r: &Routine, parts: &[Part], to: &EntryRef) -> Option<usize> {
    match &to.routine { Some(NameRef::Name(n)) if *n != r.name => return None, Some(NameRef::Ind(_)) => return None, _ => {} }
    if let Some(NameRef::Ind(_)) = to.label { return None }
    match label_of(to) { Some(l) => parts.iter().position(|p| p.label == Some(l)), None => to.routine.is_some().then_some(0) }
}

fn ends(c: &Cmd) -> bool {
    c.cond.is_none() && match &c.kind {
        CmdKind::Quit(_) | CmdKind::Halt | CmdKind::ZGoto { .. } => true,
        CmdKind::Goto(to) => to.iter().any(|a| matches!(a, Arg::One { cond: None, .. })),
        _ => false,
    }
}
/// Does the line end its block for certain? What stands behind an IF or ELSE, or in a FOR, may not run.
fn stops(cmds: &[Cmd]) -> bool {
    cmds.iter().take_while(|c| !matches!(c.kind, CmdKind::If(_) | CmdKind::Else | CmdKind::For { .. } | CmdKind::ForInd { .. })).any(ends)
}
fn falls_through(lines: &[Line]) -> bool { !lines.iter().any(|l| l.level == 0 && stops(&l.cmds)) }

fn new(args: &[NewArg], safe: &mut Safe) {
    for a in args { match a {
        NewArg::Name(n) => { safe.names.insert(*n, By::New); }
        NewArg::Except(l) if !l.iter().any(|n| matches!(n, LocalName::Ind(_))) => {
            safe.all_but(l.iter().filter_map(|n| match n { LocalName::Name(n) => Some(*n), LocalName::Ind(_) => None }).collect());
        }
        // Which ones indirection names is not known: no complaints then.
        NewArg::All | NewArg::Except(_) | NewArg::Ind(_) => safe.all_but(BTreeSet::new()),
        NewArg::Special(_) => {}
    } }
}

/// The line being read: what is safe on the lines below it, whether what comes next on it runs for certain, and what is safe
/// in the block that it begins.
struct Row { at: usize, after: Safe, sure: bool, looping: bool, block: Option<Safe> }

struct Walk<'a> { r: &'a Routine, parts: &'a [Part], me: usize, leaks: BTreeMap<(Sym, usize), Place>, changed: BTreeSet<Sym> }

impl Walk<'_> {
    fn go(&mut self) {
        let (r, parts) = (self.r, self.parts);
        let p = &parts[self.me];
        let mut first = Safe::default();
        first.names.extend(p.formals.iter().map(|f| (*f, By::Formal)));
        // One entry per level of periods; `None` once that level has ended for certain.
        let mut levels = vec![Some(first)];
        for (i, l) in r.lines.iter().enumerate().take(p.to).skip(p.from) {
            let n = l.level as usize;
            levels.truncate(n + 1);
            // Lines that no argumentless DO leads to never run.
            if levels.len() <= n { continue }
            let Some(mut safe) = levels[n].take() else { continue };
            let mut line = Row { at: i, after: safe.clone(), sure: true, looping: false, block: None };
            self.commands(&l.cmds, &mut safe, &mut line);
            levels[n] = (!stops(&l.cmds)).then_some(line.after);
            if let Some(b) = line.block { levels.push(Some(b)) }
        }
        if let Some(Some(safe)) = levels.into_iter().next() { if self.me + 1 < parts.len() { self.inside(self.me + 1, &safe) } }
    }

    fn commands(&mut self, cmds: &[Cmd], safe: &mut Safe, line: &mut Row) {
        for c in cmds {
            let at = Place { line: line.at, col: c.col };
            // Calls first: a value is known before it is stored. A job has variables of its own.
            let mut calls = vec![];
            shallow(c, &mut |to, args, goto| calls.push((to, args, goto)));
            for (to, args, goto) in calls {
                let Some(t) = target(self.r, self.parts, to) else { continue };
                self.inside(t, safe);
                if goto { continue }
                for (a, f) in args.iter().zip(&self.parts[t].formals) {
                    if let Actual::ByRef(v) = a { if self.parts[t].changed.contains(f) { self.change(v.name, at, safe, self.me) } }
                }
            }
            match &c.kind {
                CmdKind::If(_) | CmdKind::Else => line.sure = false,
                CmdKind::DoBlock => { line.block.get_or_insert_with(|| safe.clone()); }
                // Here a QUIT ends the loop, and the lines below run all the same.
                CmdKind::Quit(_) if line.looping => line.sure = false,
                CmdKind::For { var, body, args } => {
                    if let Some(v) = var { self.change(v.name, at, safe, self.me) }
                    self.body(args, body, safe, line);
                }
                CmdKind::ForInd { body, args, .. } => self.body(args, body, safe, line),
                CmdKind::Set(a) => for a in a { if let Arg::One { v, .. } = a { for t in &v.to { match t {
                    Target::Var(v) | Target::Piece { v, .. } | Target::Extract { v, .. } => self.var(v, at, safe),
                    Target::Special(_) | Target::Ind(_) => {}
                } } } },
                CmdKind::Read(a) => for a in a { if let Arg::One { v: IoArg::Var { v, .. }, .. } = a { self.var(v, at, safe) } },
                CmdKind::Merge(a) => for a in a { if let Arg::One { v, .. } = a { self.var(&v.0, at, safe) } },
                CmdKind::New(a) => {
                    new(a, safe);
                    if line.sure && c.cond.is_none() { new(a, &mut line.after) }
                }
                _ => {}
            }
            if ends(c) { break }
        }
    }

    fn body(&mut self, args: &[ForArg], body: &[Cmd], safe: &mut Safe, line: &mut Row) {
        // `F I=1:1:N` may have nothing to do.
        if let Some(ForArg::Step { to: Some(_), .. }) = args.first() { line.sure = false }
        line.looping = true;
        self.commands(body, safe, line);
    }

    fn var(&mut self, v: &Var, at: Place, safe: &Safe) { if let Var::L(v) = v { self.change(v.name, at, safe, self.me) } }

    /// All that part `t` changes for its callers happens here as well.
    fn inside(&mut self, t: usize, safe: &Safe) {
        let parts = self.parts;
        for ((name, part), at) in &parts[t].leaks { self.change(*name, *at, safe, *part) }
    }

    fn change(&mut self, name: Sym, at: Place, safe: &Safe, part: usize) {
        match safe.by(name) {
            Some(By::New) => {}
            Some(By::Formal) => { self.changed.insert(name); }
            None if self.parts[part].meant.contains(&name) => {}
            None => { self.leaks.entry((name, part)).and_modify(|p| *p = at.min(*p)).or_insert(at); }
        }
    }
}

type OnCall<'a, 'b> = &'b mut dyn FnMut(&'a EntryRef, &'a [Actual], bool);

fn each_call<'a>(cmds: &'a [Cmd], f: OnCall<'a, '_>) {
    for c in cmds {
        shallow(c, f);
        if let CmdKind::For { body, .. } | CmdKind::ForInd { body, .. } = &c.kind { each_call(body, f) }
    }
}

fn each_job<'a>(cmds: &'a [Cmd], f: &mut dyn FnMut(&'a EntryRef)) {
    for c in cmds {
        match &c.kind {
            CmdKind::Job(a) => for a in a { if let Arg::One { v, .. } = a { f(&v.call.to) } },
            CmdKind::For { body, .. } | CmdKind::ForInd { body, .. } => each_job(body, f),
            _ => {}
        }
    }
}

/// The calls of one command, without the body of a FOR. The last argument says that it is a GOTO.
fn shallow<'a>(c: &'a Cmd, f: OnCall<'a, '_>) {
    let mut e = |x: &'a Expr| expr(x, f);
    if let Some(x) = &c.cond { e(x) }
    match &c.kind {
        CmdKind::Do(a) => for a in a { match a {
            Arg::One { cond, v } => { if let Some(x) = cond { expr(x, f) } call(v, f) }
            Arg::Ind(x) => expr(x, f),
        } },
        CmdKind::Goto(a) => for a in a { match a {
            Arg::One { cond, v } => { if let Some(x) = cond { expr(x, f) } entry(v, f); f(v, &[], true) }
            Arg::Ind(x) => expr(x, f),
        } },
        CmdKind::Break(v) => v.iter().for_each(e),
        CmdKind::For { var, args, .. } => {
            if let Some(v) = var { v.subs.iter().for_each(&mut e) }
            for a in args { match a {
                ForArg::Once(x) => e(x),
                ForArg::Step { from, by, to } => { e(from); e(by); if let Some(x) = to { e(x) } }
            } }
        }
        CmdKind::ForInd { var: v, args, .. } => {
            e(&v.name);
            for a in args { match a {
                ForArg::Once(x) => e(x),
                ForArg::Step { from, by, to } => { e(from); e(by); if let Some(x) = to { e(x) } }
            } }
        }
        CmdKind::Quit(Some(x)) | CmdKind::TRollback(Some(x)) => e(x),
        CmdKind::Hang(a) | CmdKind::If(a) | CmdKind::Xecute(a) => for a in a { arg(a, &mut |x, f| expr(x, f), f) },
        CmdKind::Kill(a) => for a in a { match a {
            KillArg::One { cond, v } => { if let Some(x) = cond { expr(x, f) } var(v, f) }
            KillArg::Ind(x) => expr(x, f),
            KillArg::All | KillArg::Except(_) => {}
        } },
        CmdKind::KillNode(a) => for a in a { arg(a, &mut |v, f| var(v, f), f) },
        CmdKind::Lock(_, a) => for a in a { arg(a, &mut |l, f| { l.names.iter().for_each(|v| var(v, f)); if let Some(x) = &l.timeout { expr(x, f) } }, f) },
        CmdKind::Merge(a) => for a in a { arg(a, &mut |v, f| { var(&v.0, f); var(&v.1, f) }, f) },
        CmdKind::Open(a) | CmdKind::Use(a) | CmdKind::Close(a) => for a in a { arg(a, &mut |d, f| {
            for x in [Some(&d.dev), d.timeout.as_ref(), d.mnemonic.as_ref()].into_iter().flatten().chain(d.params.iter().filter_map(|p| p.val.as_ref())) { expr(x, f) }
        }, f) },
        CmdKind::Read(a) | CmdKind::Write(a) => for a in a { arg(a, &mut |i, f| io(i, f), f) },
        CmdKind::Set(a) => for a in a { arg(a, &mut |s, f| {
            for t in &s.to { match t {
                Target::Var(v) => var(v, f),
                Target::Piece { v, delim, from, to, .. } => { var(v, f); for x in [Some(delim), from.as_ref(), to.as_ref()].into_iter().flatten() { expr(x, f) } }
                Target::Extract { v, from, to, .. } => { var(v, f); for x in [from.as_ref(), to.as_ref()].into_iter().flatten() { expr(x, f) } }
                Target::Ind(x) => expr(x, f),
                Target::Special(_) => {}
            } }
            expr(&s.from, f)
        }, f) },
        CmdKind::Z(_, a) => for a in a { arg(a, &mut |l, f| l.iter().flatten().for_each(|x| expr(x, f)), f) },
        CmdKind::View(l) => l.iter().flatten().for_each(e),
        // JOB starts with no variables at all, and its arguments are worked out here.
        CmdKind::Job(a) => for a in a { arg(a, &mut |j, f| for a in j.call.args.iter().flatten() { if let Actual::Value(x) = a { expr(x, f) } }, f) },
        _ => {}
    }
}
fn arg<'a, T>(a: &'a Arg<T>, one: &mut dyn FnMut(&'a T, OnCall<'a, '_>), f: OnCall<'a, '_>) {
    match a { Arg::One { cond, v } => { if let Some(x) = cond { expr(x, f) } one(v, f) } Arg::Ind(x) => expr(x, f) }
}
fn io<'a>(i: &'a IoArg, f: OnCall<'a, '_>) {
    match i {
        IoArg::Tab(x) | IoArg::Char(x) | IoArg::Text(x) => expr(x, f),
        IoArg::Control(_, l) => l.iter().for_each(|x| expr(x, f)),
        IoArg::Var { v, count, timeout, .. } => { var(v, f); for x in [count.as_ref(), timeout.as_ref()].into_iter().flatten() { expr(x, f) } }
        IoArg::NewLine | IoArg::Page => {}
    }
}
fn entry<'a>(to: &'a EntryRef, f: OnCall<'a, '_>) {
    for n in [&to.label, &to.routine].into_iter().flatten() { if let NameRef::Ind(x) = n { expr(x, f) } }
    if let Some(x) = &to.offset { expr(x, f) }
}
fn call<'a>(c: &'a Call, f: OnCall<'a, '_>) {
    entry(&c.to, f);
    let args = c.args.as_deref().unwrap_or(&[]);
    for a in args { if let Actual::Value(x) = a { expr(x, f) } }
    f(&c.to, args, false)
}
fn var<'a>(v: &'a Var, f: OnCall<'a, '_>) {
    match v {
        Var::L(v) => v.subs.iter().for_each(|x| expr(x, f)),
        Var::G(Gvn::Full { subs, env, .. }) => env.iter().chain(subs).for_each(|x| expr(x, f)),
        Var::G(Gvn::Naked(l)) | Var::Ssvn(_, l) => l.iter().for_each(|x| expr(x, f)),
        Var::Ind(i) => { expr(&i.name, f); i.subs.iter().flatten().for_each(|x| expr(x, f)) }
    }
}
fn expr<'a>(x: &'a Expr, f: OnCall<'a, '_>) {
    match x {
        Expr::Lit(_) | Expr::Special(_) => {}
        Expr::Var(v) => var(v, f),
        Expr::Fn(_, l) => for a in l { match a { FnArg::Value(x) => expr(x, f), FnArg::Var(v) => var(v, f), FnArg::Omitted => {} } },
        Expr::Select(l) => for (a, b) in l { expr(a, f); expr(b, f) },
        Expr::Text(to) => entry(to, f),
        Expr::Extrinsic(c) => call(c, f),
        Expr::External(_, l) => for a in l { if let Actual::Value(x) = a { expr(x, f) } },
        Expr::Un(_, a) => expr(a, f),
        Expr::Bin(_, a, b) => { expr(a, f); expr(b, f) }
        Expr::Match { v, pat, .. } => { expr(v, f); if let PatRef::Ind(x) = pat { expr(x, f) } }
    }
}
