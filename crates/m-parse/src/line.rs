//! Lines and routines, and what a syntax error does to a line.
//!
//! What YottaDB does when a line does not parse, found by running such lines:
//! - The commands before the bad one run. The bad one raises its error as a whole: none of its arguments run, and its
//!   postcondition is not looked at. Nothing behind it exists.
//! - A FOR owns the rest of its line, so an error in its header or body takes the place of the outermost FOR.
//! - A constant false IF makes everything behind it dead, and the error moves up to that IF.
//! - Some errors wait until a value is needed, see `Expr::raise`. They are not errors of the line.

use crate::ast::*;
use crate::cmd::never;
use crate::intern::intern;
use crate::scan::*;
use m_value::err::codes::*;
use m_value::Code;
use std::collections::HashMap;
use std::rc::Rc;

/// What a check of a routine finds, in the words of YottaDB's compiler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Problem {
    /// Counted from 0.
    pub line: usize,
    /// Byte offset in the line.
    pub at: usize,
    pub code: Code,
}

pub(crate) fn routine(name: &[u8], src: &[u8], mut problems: Option<&mut Vec<Problem>>) -> Routine {
    let mut r = Routine { name: intern(name), lines: vec![], labels: HashMap::new(), src: vec![] };
    let mut uses = vec![];
    // How many periods a line may have: one more than the line before it if there was a DO without arguments.
    let mut open = 0;
    for (n, raw) in source_lines(src).enumerate() {
        r.src.push(as_text(raw));
        let mut p = P::new(raw.strip_suffix(b"\r").unwrap_or(raw));
        if problems.is_some() { p.notes = Some(Notes::default()) }
        let (mut line, mut bad) = parse_line(&mut p);
        if let Some(label) = line.label {
            if r.labels.contains_key(&label) {
                bad = Some(Bad { code: MULTLAB, at: 0 });
                line = Line { label: Some(label), cmds: Rc::new([error(Bad { code: MULTLAB, at: 0 })]), ..Line::default() };
            } else {
                r.labels.insert(label, n);
            }
        }
        let level = line.level as u32;
        r.lines.push(line);
        // Lines that are too deep can never run, and YottaDB does not look at them.
        if level > open { continue }
        if let (Some(out), Some(notes)) = (&mut problems, p.notes) {
            open = level + notes.block as u32;
            report(out, n, bad, &notes);
            uses.extend(notes.uses.into_iter().map(|u| (n, u)));
        }
    }
    if let Some(out) = problems { check_calls(&r, &uses, out) }
    r
}

fn source_lines(src: &[u8]) -> impl Iterator<Item = &[u8]> {
    let src = src.strip_suffix(b"\n").unwrap_or(src);
    src.split(|&c| c == b'\n').take(if src.is_empty() { 0 } else { usize::MAX })
}
/// The line as $TEXT gives it: tabs between the label and the first command or comment turn into blanks.
fn as_text(raw: &[u8]) -> Vec<u8> {
    let mut v = raw.to_vec();
    let blank = |c: &u8| matches!(c, b' ' | b'\t');
    let from = v.iter().position(blank).unwrap_or(v.len());
    v[from..].iter_mut().take_while(|c| blank(c)).for_each(|c| *c = b' ');
    v
}

fn error(b: Bad) -> Cmd { Cmd { col: b.at as u32, cond: None, kind: CmdKind::Error(b.code) } }

fn parse_line(p: &mut P) -> (Line, Option<Bad>) {
    let mut line = Line::default();
    let head = match line_start(p, &mut line) {
        Ok(end) => end,
        Err(b) => {
            line.cmds = Rc::new([error(b)]);
            return (line, Some(b));
        }
    };
    let (cmds, bad) = body(p, Some(head));
    line.cmds = cmds.into();
    (line, bad)
}

/// Label, formal parameters and periods. Returns where the first two end.
fn line_start(p: &mut P, line: &mut Line) -> R<usize> {
    if !p.stop() {
        line.label = p.label();
        if line.label.is_none() { return p.bad(LSEXPECTED) }
        if p.peek() == b'(' { line.formals = Some(formals(p)?) } else { p.eat(b':'); }
        if !p.stop() { return p.bad(LSEXPECTED) }
    }
    let head = p.i;
    loop {
        match p.peek() { b' ' | b'\t' => {} b'.' => line.level = line.level.saturating_add(1), _ => break }
        p.i += 1;
    }
    if line.level > 0 && line.formals.is_some() {
        line.level = 0;
        return p.bad(NESTFORMP);
    }
    Ok(head)
}
fn formals(p: &mut P) -> R<Vec<Sym>> {
    p.i += 1;
    let mut v = vec![];
    if p.eat(b')') { return Ok(v) }
    loop {
        let at = p.i;
        let Some(name) = p.sym() else { return p.bad(NAMEEXPECTED) };
        if v.contains(&name) { return p.bad_at(MULTFORMPARM, at) }
        v.push(name);
        if v.len() > crate::expr::MAX_ACTUALS { return p.bad(MAXACTARG) }
        if !p.eat(b',') { break }
    }
    p.need(b')', COMMAORRPAREXP)?;
    Ok(v)
}

/// The commands from here on, and the error that cut them short. `head` is where the label ends in a line of a routine.
fn body(p: &mut P, head: Option<usize>) -> (Vec<Cmd>, Option<Bad>) {
    let from = p.mark();
    let mut out = vec![];
    let Err(mut bad) = p.commands(&mut out) else { return (out, None) };
    if let Some(cut) = before_open_string(p.s, bad) {
        // YottaDB reads one token ahead, and a string without an end spoils the token in front of it as well.
        let text = [&p.s[..cut], &[NO_TOKEN]].concat();
        let end = p.s.len();
        if head == Some(cut) {
            let bad = Bad { code: LSEXPECTED, at: if cut == 0 { 0 } else { end } };
            return (vec![error(bad)], Some(bad));
        }
        let mut q = P::new(&text);
        p.back(from);
        q.i = p.i.min(cut);
        q.notes = p.notes.take();
        out.clear();
        if let Err(b) = q.commands(&mut out) {
            let code = if b.code == FCNSVNEXPECTED && p.s[cut] == b'$' { RTNNAME } else { b.code };
            bad = Bad { at: if b.at >= cut { end } else { b.at }, code };
        }
        p.notes = q.notes;
    }
    if let Some(i) = out.iter().position(|c| never(&c.kind)) { out.truncate(i) }
    out.push(error(bad));
    (out, Some(bad))
}

/// If the error is at a string that never ends, or at the token in front of one: where that token begins. `$name(` keeps
/// its parenthesis. Patterns are not read token by token, so a pattern in front of the string is not spoiled.
fn before_open_string(s: &[u8], bad: Bad) -> Option<usize> {
    let in_pattern = matches!(bad.code, PATLIT | PATCODE | PATCLASS | PATUPPERLIM);
    let (mut i, mut last) = (0, [0; 4]);
    while i < s.len() && s[i] != b';' {
        if s[i] == b'"' && (P { i, ..P::new(s) }).quoted().is_none() {
            let [d, c, _, before] = last;
            if i == 0 || (bad.at != i && bad.at != before) || (in_pattern && s[before] != b'?') { return None }
            let function = s[before] == b'(' && s[c] == b'$' && !(s[d] == b'$' && d + 1 == c);
            return Some(if function { i } else { before });
        }
        last = [last[1], last[2], last[3], i];
        i = match s[i] {
            b'?' => match m_value::pattern::parse(&s[i + 1..]) {
                Ok((_, used)) => {
                    last = [last[1], last[2], last[3], i + 1 + used];
                    i + 1 + used
                }
                Err(_) => i + 1,
            },
            _ => token_end(s, i),
        };
    }
    None
}

/// Text without label and periods. Any error of syntax makes all of it fail.
pub(crate) fn text(src: &[u8]) -> R<Rc<[Cmd]>> {
    let mut p = P::new(src);
    let (cmds, bad) = body(&mut p, None);
    match bad { None => Ok(cmds.into()), Some(b) => Err(b) }
}

// ---- checks of a whole routine

fn report(out: &mut Vec<Problem>, line: usize, bad: Option<Bad>, notes: &Notes) {
    let from = out.len();
    out.extend(notes.soft.iter().chain(&bad).map(|b| Problem { line, at: b.at, code: b.code }));
    out[from..].sort_by_key(|p| p.at);
}

/// Calls to labels of the same routine: YottaDB complains when it compiles, and raises an error of its own when the call
/// is reached.
fn check_calls(r: &Routine, uses: &[(usize, LabelUse)], out: &mut Vec<Problem>) {
    for (line, u) in uses {
        let formals = r.labels.get(&u.label).map(|&l| r.lines[l].formals.as_ref().map(Vec::len));
        let (at, code) = match (formals, &u.args) {
            (None, _) => (u.at, LABELMISSING),
            (Some(None), Some(_)) => (u.at, FMLLSTMISSING),
            (Some(Some(f)), Some(a)) if a.len() > f => (a[f], ACTLSTTOOLONG),
            _ => continue,
        };
        out.push(Problem { line: *line, at, code });
    }
    out.sort_by_key(|p| p.line);
}
