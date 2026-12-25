//! Loads globals from text files, line by line, so that files larger than memory work.

use m_store::Store;
use m_value::{subs, Val};
use std::io::{self, BufRead, BufReader};
use std::path::Path;

/// Sets that go into the database in one transaction.
const BATCH: u32 = 2000;

struct Loader<'a> { store: &'a dyn Store, job: u32, open: u32, count: u64 }

fn broken(e: m_store::StoreErr) -> io::Error { io::Error::other(format!("database: {e:?}")) }

impl Loader<'_> {
    fn set(&mut self, r: &Ref, v: &[u8]) -> io::Result<()> {
        if self.open == 0 { self.store.t_start(self.job).map_err(broken)? }
        self.store.set(self.job, &r.name, &subs::encode(&r.subs), v).map_err(broken)?;
        self.open += 1;
        self.count += 1;
        if self.open == BATCH { self.commit()? }
        Ok(())
    }
    fn commit(&mut self) -> io::Result<()> {
        if std::mem::take(&mut self.open) > 0 { self.store.t_commit(self.job).map_err(broken)? }
        Ok(())
    }
}

struct Ref { name: Vec<u8>, subs: Vec<Val> }

/// The lines of a file without their ends. A CR belongs to the end if the first line has one.
struct Lines { from: BufReader<std::fs::File>, cr: Option<bool>, at: u64, path: String }

impl Lines {
    fn open(p: &Path) -> io::Result<Lines> {
        let path = p.display().to_string();
        let f = std::fs::File::open(p).map_err(|e| io::Error::new(e.kind(), format!("{path}: {e}")))?;
        Ok(Lines { from: BufReader::with_capacity(1 << 20, f), cr: None, at: 0, path })
    }
    fn next(&mut self, b: &mut Vec<u8>) -> io::Result<bool> {
        b.clear();
        if self.from.read_until(b'\n', b)? == 0 { return Ok(false) }
        self.at += 1;
        if b.last() == Some(&b'\n') { b.pop(); }
        let cr = *self.cr.get_or_insert(b.last() == Some(&b'\r'));
        if cr && b.last() == Some(&b'\r') { b.pop(); }
        Ok(true)
    }
    fn bad(&self, why: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, format!("{}, line {}: {why}", self.path, self.at)) }
}

/// The format of %GO and MVTS: two header lines, then a reference and its value on alternating lines.
pub fn gsa(store: &dyn Store, job: u32, p: &Path) -> io::Result<u64> {
    let mut l = Lines::open(p)?;
    let (mut r, mut v) = (vec![], vec![]);
    let mut to = Loader { store, job, open: 0, count: 0 };
    if !l.next(&mut r)? || !l.next(&mut r)? { return Ok(0) }
    while l.next(&mut r)? && r.starts_with(b"^") {
        if !l.next(&mut v)? { return Err(l.bad("a reference without a value")) }
        let mut s = Scan { b: &r, i: 0 };
        let name = s.reference().filter(|_| s.i == r.len()).ok_or_else(|| l.bad("not a global reference"))?;
        to.set(&name, &v)?;
    }
    to.commit()?;
    Ok(to.count)
}

/// ZWRITE format: `^X(1,"a")="text"_$C(10)`. Lines that do not begin with a caret are headers.
pub fn zwr(store: &dyn Store, job: u32, p: &Path) -> io::Result<u64> {
    let mut l = Lines::open(p)?;
    let mut b = vec![];
    let mut to = Loader { store, job, open: 0, count: 0 };
    while l.next(&mut b)? {
        if !b.starts_with(b"^") { continue }
        let mut s = Scan { b: &b, i: 0 };
        let node = s.reference().and_then(|r| s.eat(b'=').then_some(r)).and_then(|r| Some((r, s.value()?)));
        let (r, v) = node.filter(|_| s.i == b.len()).ok_or_else(|| l.bad("not a line of ZWRITE format"))?;
        to.set(&r, &v)?;
    }
    to.commit()?;
    Ok(to.count)
}

struct Scan<'a> { b: &'a [u8], i: usize }

impl Scan<'_> {
    fn peek(&self) -> Option<u8> { self.b.get(self.i).copied() }
    fn eat(&mut self, c: u8) -> bool { let ok = self.peek() == Some(c); self.i += ok as usize; ok }
    fn word(&mut self, f: impl Fn(u8) -> bool) -> &[u8] {
        let from = self.i;
        while self.peek().is_some_and(&f) { self.i += 1 }
        &self.b[from..self.i]
    }

    fn reference(&mut self) -> Option<Ref> {
        if !self.eat(b'^') { return None }
        let name = self.word(|c| c.is_ascii_alphanumeric() || c == b'%').to_vec();
        let mut subs = vec![];
        if name.is_empty() { return None }
        if self.eat(b'(') {
            loop {
                subs.push(Val::str(&self.value()?));
                if self.eat(b')') { break }
                if !self.eat(b',') { return None }
            }
        }
        Some(Ref { name, subs })
    }

    /// Strings, numbers and `$C(...)`, joined with underscores.
    fn value(&mut self) -> Option<Vec<u8>> {
        let mut o = vec![];
        loop {
            match self.peek()? {
                b'"' => self.string(&mut o)?,
                b'$' => self.chars(&mut o)?,
                _ => {
                    let n = self.word(|c| c.is_ascii_digit() || matches!(c, b'.' | b'-' | b'+' | b'E'));
                    if n.is_empty() { return None }
                    o.extend_from_slice(n);
                }
            }
            if !self.eat(b'_') { return Some(o) }
        }
    }
    fn string(&mut self, o: &mut Vec<u8>) -> Option<()> {
        self.i += 1;
        loop {
            let part = self.word(|c| c != b'"').to_vec();
            o.extend(part);
            if !self.eat(b'"') { return None }
            if !self.eat(b'"') { return Some(()) }
            o.push(b'"');
        }
    }
    /// $C, $CHAR, $ZCH, $ZCHAR
    fn chars(&mut self, o: &mut Vec<u8>) -> Option<()> {
        self.i += 1;
        let f = self.word(|c| c.is_ascii_alphabetic()).to_ascii_uppercase();
        if !matches!(&f[..], b"C" | b"CHAR" | b"ZCH" | b"ZCHAR") || !self.eat(b'(') { return None }
        loop {
            let n = std::str::from_utf8(self.word(|c| c.is_ascii_digit())).ok()?.parse::<u8>().ok()?;
            o.push(n);
            if self.eat(b')') { return Some(()) }
            if !self.eat(b',') { return None }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_zwrite_lines() {
        let b = br#"^X(1,"a""b",$C(1)_"x",-.5)="v"_$C(10,13)_"w""""#;
        let mut s = Scan { b, i: 0 };
        let r = s.reference().unwrap();
        assert_eq!(r.name, b"X");
        assert_eq!(r.subs.iter().map(|v| v.bytes().into_owned()).collect::<Vec<_>>(), [&b"1"[..], b"a\"b", b"\x01x", b"-.5"]);
        assert!(s.eat(b'='));
        assert_eq!(s.value().unwrap(), b"v\n\rw\"");
        assert_eq!(s.i, b.len());
    }

    #[test]
    fn refuses_what_is_not_a_value() {
        for b in [&b"\"a"[..], b"$X(1)", b"$C(300)", b"", b"\"a\"_"] { assert!(Scan { b, i: 0 }.value().is_none(), "{b:?}") }
    }
}
