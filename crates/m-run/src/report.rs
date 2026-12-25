//! What YottaDB's compiler says about source that is wrong, and how messages look when they are shown.

use crate::codes;
use crate::job::Job;
use crate::stop::{message, R};
use m_parse::Problem;
use m_value::MErr;
use std::path::Path;

/// A message with others chained to it, each on a line of its own. $ZSTATUS keeps the commas.
pub fn chained(t: &[u8]) -> Vec<u8> {
    let mut o = Vec::with_capacity(t.len());
    for (i, c) in t.iter().enumerate() {
        let next = |w: &[u8]| t[i + 1..].starts_with(w);
        o.push(if *c == b',' && (next(b"%YDB-") || next(b"%SYSTEM-")) { b'\n' } else { *c });
    }
    o
}

/// The source line and under it a mark at byte `at`. Tabs stay, so that the mark is at the right place.
pub fn marked(line: &[u8], at: usize) -> Vec<u8> {
    let mut o = [b"\t", line, b"\n\t"].concat();
    o.extend((0..at).map(|i| if line.get(i) == Some(&b'\t') { b'\t' } else { b' ' }));
    o.extend(b"^-----");
    o
}

fn in_name(c: &u8) -> bool { c.is_ascii_alphanumeric() || *c == b'%' }
/// Where the name begins that ends before `end`.
fn start(line: &[u8], end: usize) -> usize { line[..end].iter().rposition(|c| !in_name(c)).map_or(0, |i| i + 1) }

/// The label of the call whose argument list is open at `at`.
fn called(line: &[u8], at: usize) -> &[u8] {
    let (mut depth, mut quoted) = (0, false);
    for (i, c) in line[..at.min(line.len())].iter().enumerate().rev() {
        match c {
            b'"' => quoted = !quoted,
            _ if quoted => {}
            b')' => depth += 1,
            b'(' if depth > 0 => depth -= 1,
            b'(' => return &line[start(line, i)..i],
            _ => {}
        }
    }
    b""
}
/// The label of a call that was noted at `at`: for DO and `$$` that is one byte after the label's end, or the end of the
/// line; for GOTO it is where the label begins.
fn label_near(line: &[u8], at: usize) -> &[u8] {
    let at = at.min(line.len());
    if is_goto(line, at) {
        let n = line[at..].iter().take_while(|c| in_name(c)).count();
        return &line[at..at + n];
    }
    let end = if at > 0 && in_name(&line[at - 1]) { at } else { at.saturating_sub(1) };
    &line[start(line, end)..end]
}
/// Do the arguments that `at` belongs to follow a GOTO?
fn is_goto(line: &[u8], at: usize) -> bool {
    let mut quoted = false;
    let blank = |c: &u8| matches!(c, b' ' | b'\t');
    let gap = line[..at].iter().rposition(|c| { quoted ^= *c == b'"'; !quoted && blank(c) }).unwrap_or(0);
    let word = line[..gap].iter().rposition(|c| { quoted ^= *c == b'"'; !quoted && (blank(c) || *c == b'.') }).map_or(0, |i| i + 1);
    let word = line[word..gap].split(|c| *c == b':').next().unwrap_or(b"");
    word.eq_ignore_ascii_case(b"G") || word.eq_ignore_ascii_case(b"GOTO")
}

/// Is it a call that leads nowhere?
pub fn is_call(p: &Problem) -> bool { [codes::LABELMISSING.num, codes::FMLLSTMISSING.num, codes::ACTLSTTOOLONG.num].contains(&p.code.num) }

/// All messages about a routine: first what is wrong within the lines, then the calls that lead nowhere.
fn compiler(src: &[u8], found: &[Problem], file: &[u8]) -> Vec<Vec<u8>> {
    let src: Vec<&[u8]> = src.split(|c| *c == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).collect();
    let line = |p: &Problem| src.get(p.line).copied().unwrap_or(b"");
    let place = |p: &Problem| [format!("\t\tAt column {}, line {}, source module ", p.at + 1, p.line + 1).as_bytes(), file].concat();
    let mut out = vec![];
    for p in found.iter().filter(|p| !is_call(p)) {
        out.extend([marked(line(p), p.at), place(p), message(&MErr::new(p.code), b'%')]);
    }
    for p in found.iter().filter(|p| is_call(p)) {
        let label = if p.code.num == codes::ACTLSTTOOLONG.num { called(line(p), p.at) } else { label_near(line(p), p.at) };
        let more = if p.code.num == codes::LABELMISSING.num {
            [b"%YDB-I-SRCNAM, in source module ", file].concat()
        } else {
            [b"%YDB-I-SRCLOC, ", &place(p)[..]].concat()
        };
        out.extend([message(&MErr::with(p.code, label), b'%'), more]);
    }
    out
}

/// One error in a routine, for tools: line and column (in bytes) count from 1. The column is the one that YottaDB's compiler
/// names. For a missing label it names none, and here it is where the label is called.
pub struct Found { pub line: usize, pub column: usize, pub name: &'static str, pub text: String }

/// One routine read from a file.
pub struct Read { pub routine: m_parse::Routine, found: Vec<Problem> }
pub fn read(name: &[u8], src: &[u8]) -> Read { let (routine, found) = m_parse::check_routine(name, src); Read { routine, found } }

/// All errors in a routine, in the order of its lines.
pub fn problems(r: &Read, src: &[u8]) -> Vec<Found> {
    let mut found: Vec<&Problem> = r.found.iter().collect();
    found.sort_by_key(|p| (p.line, p.at));
    let lines: Vec<&[u8]> = src.split(|c| *c == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).collect();
    found.iter().map(|p| {
        let line = lines.get(p.line).copied().unwrap_or(b"");
        let label = if p.code.num == codes::ACTLSTTOOLONG.num { called(line, p.at) } else if is_call(p) { label_near(line, p.at) } else { b"" };
        let whole = String::from_utf8_lossy(&message(&MErr::with(p.code, label), b'%')).into_owned();
        // Some texts have tabs and line breaks in them.
        let text = whole.split_once(", ").map_or("", |w| w.1).split_whitespace().collect::<Vec<_>>().join(" ");
        let at = if p.code.num == codes::LABELMISSING.num && !label.is_empty() { label.as_ptr() as usize - line.as_ptr() as usize } else { p.at };
        Found { line: p.line + 1, column: at + 1, name: p.code.name, text }
    }).collect()
}

/// What compiling gives in $ZCSTATUS: the number of the only error, or one that stands for several. Calls that lead nowhere
/// count only when nothing else is wrong.
fn status(found: &[Problem]) -> u32 {
    const SEVERAL: u32 = 150372730;
    let mut lines = found.iter().filter(|p| !is_call(p));
    match (lines.next(), lines.next()) {
        (Some(_), Some(_)) => SEVERAL,
        (Some(p), None) => p.code.num,
        _ => found.last().map_or(1, |p| p.code.num),
    }
}

/// Does an option list such as $ZCOMPILE want warnings?
fn wants(options: &[u8], usual: bool) -> bool {
    let words = options.to_ascii_uppercase();
    let said = words.split(|c| *c == b' ' || *c == b'\t').rev().find_map(|w| match w {
        w if w.starts_with(b"-NOW") => Some(false),
        w if w.starts_with(b"-W") => Some(true),
        _ => None,
    });
    said.unwrap_or(usual)
}

impl Job {
    /// YottaDB compiles a routine when it first links the source as it is now, and then complains, unless $ZCOMPILE has
    /// `-NOWARNING`. We compile in every process; within one, the same source is reported once.
    pub fn compiled(&mut self, found: &[Problem], src: &[u8], file: &Path) -> R<()> {
        if self.sv.quiet || self.dev.was_there(file) || !self.ses.first_time(file, src) { return Ok(()) }
        self.sv.zcstatus = status(found);
        if found.is_empty() || !wants(&self.sv.zcompile, true) { return Ok(()) }
        let text = compiler(src, found, &self.dev.full(file)).join(&b'\n');
        Ok(self.dev.message(&text)?)
    }

    /// ZCOMPILE: there are no object files here, so all it does is to say what is wrong.
    pub fn zcompile(&mut self, arg: &[u8]) -> R<()> {
        let warn = wants(arg, true);
        self.sv.zcstatus = 1;
        for w in arg.split(|c| *c == b' ').filter(|w| !w.is_empty() && w[0] != b'-') {
            let name = if w.rsplit(|c| *c == b'/').next().is_some_and(|n| n.contains(&b'.')) { w.to_vec() } else { [w, b".m"].concat() };
            let file = self.dev.dir.join(crate::svn::text_path(&name));
            let Some(src) = self.eng.read(&file) else {
                self.dev.message(&message(&MErr::with(codes::FILENOTFND, name), b'%'))?;
                continue;
            };
            let found = m_parse::check_routine(b"ZCOMPILE", &src).1;
            if !self.dev.was_there(&file) { self.ses.first_time(&file, &src); }
            if found.is_empty() { continue }
            self.sv.zcstatus = status(&found);
            if warn {
                let text = compiler(&src, &found, &self.dev.full(&file)).join(&b'\n');
                self.dev.message(&text)?;
            }
        }
        Ok(())
    }
}
