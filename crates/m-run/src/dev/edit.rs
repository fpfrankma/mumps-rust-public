//! Editing a line in place: READ with EDITING, and the prompt of direct mode. Writes the same control sequences as YottaDB
//! does on an xterm, among them its habit of stepping back and forth once after every typed character.

use super::queue::{Got, Limit};
use super::term::{Seqs, Term};
use m_value::Res;

/// Old lines of direct mode and where the Up and Down keys are in them: -1 and `len` are the empty lines at either end.
#[derive(Default)]
pub struct History { lines: Vec<Vec<u8>>, at: isize }

impl History {
    pub fn add(&mut self, l: &[u8]) {
        if !l.is_empty() && self.lines.last().is_none_or(|x| x != l) { self.lines.push(l.to_vec()) }
        self.at = self.lines.len() as isize;
    }
    fn step(&mut self, back: bool) -> Vec<u8> {
        self.at = if back { (self.at - 1).max(-1) } else { (self.at + 1).min(self.lines.len() as isize) };
        usize::try_from(self.at).ok().and_then(|i| self.lines.get(i).cloned()).unwrap_or_default()
    }
}

/// Direct mode's part: the prompt, which the Up and Down keys write anew.
pub struct Direct<'a> { pub prompt: &'a [u8], pub old: &'a mut History }

pub struct Edit<'a, 'b> {
    t: &'a mut Term,
    direct: Option<Direct<'b>>,
    buf: Vec<u8>,
    pos: usize,
    /// Column of the first character.
    start: usize,
    insert: bool,
}

enum Step { More, Done(bool) }

impl<'a, 'b> Edit<'a, 'b> {
    pub fn new(t: &'a mut Term, direct: Option<Direct<'b>>) -> Self {
        let start = direct.as_ref().map_or(t.st.x.max(0) as usize, |d| d.prompt.len());
        let insert = t.inserting();
        Edit { t, direct, buf: vec![], pos: 0, start, insert }
    }

    pub fn len(&self) -> i64 { self.buf.len() as i64 }

    pub fn run(&mut self, max: usize, lim: &Limit) -> Res<(Vec<u8>, bool)> {
        while self.buf.len() < max {
            self.t.out.flush()?;
            let c = match self.t.key(lim)? {
                Ok(c) => c,
                Err(Got::Timeout) => { self.t.st.ended(b""); return Ok((self.buf.clone(), false)) }
                Err(_) => return Ok((self.buf.clone(), true)),
            };
            if let Step::Done(in_time) = self.key(c, lim)? { return Ok((self.buf.clone(), in_time)) }
        }
        self.t.st.ended(b"");
        Ok((self.buf.clone(), true))
    }

    fn key(&mut self, c: u8, lim: &Limit) -> Res<Step> {
        let end = self.buf.len();
        match c {
            27 => return self.sequence(lim),
            _ if self.t.is_term(c) => { self.t.st.ended(&[c]); return Ok(Step::Done(true)) }
            1 => self.go(0)?,
            2 => self.go(self.pos.saturating_sub(1))?,
            4 if end == 0 && self.direct.is_some() => { self.t.st.zeof = true; return Ok(Step::Done(true)) }
            4 => self.delete()?,
            5 => self.go(end)?,
            6 => self.go((self.pos + 1).min(end))?,
            11 => { self.blank(self.pos, end - self.pos)?; self.buf.truncate(self.pos) }
            21 => self.clear()?,
            127 if self.pos == 0 => {}
            127 => self.rub_out()?,
            c => { let c = self.t.upper(c); self.typed(c)? }
        }
        Ok(Step::More)
    }

    fn sequence(&mut self, lim: &Limit) -> Res<Step> {
        let (s, how) = self.t.sequence(lim)?;
        match s.as_slice() {
            b"\x1bOA" => self.other_line(true)?,
            b"\x1bOB" => self.other_line(false)?,
            b"\x1bOC" => self.go((self.pos + 1).min(self.buf.len()))?,
            b"\x1bOD" => self.go(self.pos.saturating_sub(1))?,
            b"\x1b[2~" => self.insert = !self.insert,
            b"\x1b[3~" => self.delete()?,
            _ if how == Seqs::Good && !self.t.escapes() => {}
            _ => {
                self.t.st.ended(&s);
                if how == Seqs::Bad { self.t.st.za = 2 }
                return Ok(Step::Done(how != Seqs::Cut));
            }
        }
        Ok(Step::More)
    }

    /// Row and column of the character with this index, counted from the row where the line began.
    fn cell(&self, i: usize) -> (usize, usize) {
        let at = self.start + i;
        if self.t.st.wraps() { let w = self.t.st.width as usize; (at / w, at % w) } else { (0, at) }
    }

    fn go(&mut self, to: usize) -> Res<()> {
        self.step(self.pos, to)?;
        self.pos = to;
        Ok(())
    }

    fn step(&mut self, from: usize, to: usize) -> Res<()> {
        let ((r0, mut c0), (r1, c1)) = (self.cell(from), self.cell(to));
        let mut o = b"\x1b[A".repeat(r0.saturating_sub(r1));
        if r1 > r0 { o.extend(b"\n".repeat(r1 - r0)); c0 = 0 }
        if c1 < c0 { o.extend(vec![8; c0 - c1]) } else { o.extend(b"\x1b[C".repeat(c1 - c0)) }
        self.t.out.put(&o)
    }

    /// Writes text whose first character has index `at`, going to the next row after the last column.
    fn put(&mut self, at: usize, text: &[u8]) -> Res<()> {
        let mut o = Vec::with_capacity(text.len());
        for (i, c) in text.iter().enumerate() {
            o.push(*c);
            if self.cell(at + i + 1).0 > self.cell(at + i).0 { o.push(b'\n') }
        }
        self.t.out.put(&o)
    }

    /// Blanks `n` places from `at` on and comes back.
    fn blank(&mut self, at: usize, n: usize) -> Res<()> {
        self.put(at, &vec![b' '; n])?;
        self.step(at + n, at)
    }

    /// Writes the line from `from` on and comes back there.
    fn rest(&mut self, from: usize) -> Res<()> {
        let r = self.buf[from..].to_vec();
        self.put(from, &r)?;
        self.step(self.buf.len(), from)
    }

    fn typed(&mut self, c: u8) -> Res<()> {
        let p = self.pos;
        self.blank(p, self.buf.len() - p)?;
        if self.insert || p == self.buf.len() { self.buf.insert(p, c) } else { self.buf[p] = c }
        self.rest(p)?;
        self.go(p + 1)
    }

    fn rub_out(&mut self) -> Res<()> {
        self.go(self.pos - 1)?;
        let p = self.pos;
        self.blank(p, self.buf.len() - p)?;
        self.buf.remove(p);
        self.rest(p)
    }

    fn delete(&mut self) -> Res<()> {
        let p = self.pos;
        if p >= self.buf.len() { return Ok(()) }
        self.blank(p, self.buf.len() - p)?;
        self.buf.remove(p);
        self.rest(p)
    }

    fn clear(&mut self) -> Res<()> {
        self.go(0)?;
        self.blank(0, self.buf.len())?;
        self.buf.clear();
        Ok(())
    }

    fn other_line(&mut self, back: bool) -> Res<()> {
        let text = match &mut self.direct {
            Some(d) => {
                let new = d.old.step(back);
                self.t.out.put(&[b"\r", d.prompt, b"\x1b[K"].concat())?;
                self.buf.clear();
                new
            }
            None => { self.clear()?; if back { self.t.last().to_vec() } else { vec![] } }
        };
        self.fill(&text)
    }

    /// Shows an old line for editing, cursor behind it.
    fn fill(&mut self, text: &[u8]) -> Res<()> {
        self.buf = text.to_vec();
        self.pos = text.len();
        self.put(0, text)
    }

    /// RECALL in direct mode lists old lines or brings one back. True: it was a RECALL, and the line is being edited again.
    pub fn recall(&mut self) -> Res<bool> {
        let line = std::mem::take(&mut self.buf);
        let Some(arg) = recall_arg(&line) else { self.buf = line; return Ok(false) };
        let Some(d) = &self.direct else { return Ok(false) };
        let old = &d.old.lines;
        let mut o = b"\n\n".to_vec();
        let mut text = vec![];
        let fail = |o: &mut Vec<u8>, t: &str| o.extend(format!("Recall Error : {t}\n\n").bytes());
        if arg.is_empty() {
            for (i, l) in old.iter().enumerate() { o.extend([format!(" {} ", i + 1).as_bytes(), l, b"\n"].concat()) }
            o.push(b'\n');
        } else if arg.iter().all(u8::is_ascii_digit) {
            let n = std::str::from_utf8(arg).ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(usize::MAX);
            if n > old.len() { fail(&mut o, "Number exceeds limit") } else if n > 0 { text = old[n - 1].clone() }
        } else {
            match old.iter().rev().find(|l| l.starts_with(arg)) {
                Some(l) => text = l.clone(),
                None => fail(&mut o, "No matching string"),
            }
        }
        o.extend_from_slice(d.prompt);
        self.t.out.put(&o)?;
        self.fill(&text)?;
        Ok(true)
    }
}

/// What follows RECALL or a shorter form of it down to REC, in either case.
fn recall_arg(line: &[u8]) -> Option<&[u8]> {
    let n = line.iter().take_while(|c| **c != b' ').count();
    let word = line[..n].to_ascii_uppercase();
    if n < 3 || !b"RECALL".starts_with(&word) { return None }
    Some(line.get(n + 1..).unwrap_or(b""))
}
