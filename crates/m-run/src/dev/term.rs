//! The terminal: what WRITE does to the cursor, and READ with echo, terminators, escape sequences and time limits.

use super::codes;
use super::edit::Edit;
use super::line::Line;
use super::out::Stdout;
use super::params::Par;
use super::queue::{Got, Limit};
use super::state::{positive, Closed, Dev, State};
use m_value::{MErr, Res};

/// FILTER=
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seq { None, Start, Csi, Inter }

pub struct Term {
    pub st: State,
    pub line: Line,
    pub out: Stdout,
    echo: bool,
    escape: bool,
    pasthru: bool,
    convert: bool,
    cenable: bool,
    typeahead: bool,
    pub editing: bool,
    insert: bool,
    ttsync: bool,
    hostsync: bool,
    readsync: bool,
    ctrap: u32,
    term: [bool; 256],
    usual_term: bool,
    filter_chars: bool,
    filter_esc: bool,
    seq: Seq,
    /// Lines that echo has begun in this READ.
    rows: i64,
    /// What the Up key brings back in a READ with EDITING.
    last: Vec<u8>,
    open: bool,
}

const USUAL: [u8; 3] = [10, 13, 27];

fn set_of(b: &[u8]) -> [bool; 256] {
    let mut t = [false; 256];
    for c in b { t[*c as usize] = true }
    t
}

/// `$C(1,2)` for the characters that are in the set.
fn list_of(has: impl Fn(u8) -> bool) -> String {
    let l: Vec<String> = (0..=255).filter(|c| has(*c)).map(|c| c.to_string()).collect();
    format!("$C({})", l.join(","))
}

impl Term {
    pub fn new(line: Line, out: Stdout, rows: i64, cols: i64) -> Term {
        Term {
            st: State::new(cols, rows), line, out, echo: true, escape: false, pasthru: false, convert: false, cenable: true, typeahead: true,
            editing: false, insert: true, ttsync: true, hostsync: false, readsync: false, ctrap: 0, term: set_of(&USUAL), usual_term: true,
            filter_chars: false, filter_esc: false, seq: Seq::None, rows: 0, last: vec![], open: true,
        }
    }

    /// The same terminal under another name, with a cursor of its own.
    pub fn twin(&self) -> Term { Term::new(self.line.clone(), self.out.clone(), self.st.length, self.st.width) }

    pub fn is_term(&self, c: u8) -> bool { self.term[c as usize] }
    pub fn upper(&self, c: u8) -> u8 { if self.convert { c.to_ascii_uppercase() } else { c } }
    pub fn trapped(&self, c: u8) -> bool { c < 32 && self.ctrap >> c & 1 == 1 }

    /// Echo of one key. When it fills the line, the cursor goes on to the next one at once.
    fn echo(&mut self, c: u8) -> Res<()> {
        if !self.echo { return Ok(()) }
        self.out.put(&[c])?;
        self.st.x += 1;
        if !self.st.wraps() || self.st.x < self.st.width { return Ok(()) }
        self.st.x -= self.st.width;
        self.st.down(1);
        self.rows += 1;
        // Only READ * can begin beyond the edge; then the terminal has gone to the next line by itself.
        if self.st.x == 0 { self.out.put(b"\n") } else { Ok(()) }
    }

    /// A READ that starts beyond the right edge goes to the next line first.
    fn enter_line(&mut self) -> Res<()> {
        if !self.echo || !self.st.wraps() || self.st.x < self.st.width { return Ok(()) }
        self.st.down(self.st.x / self.st.width);
        self.st.x %= self.st.width;
        self.rows += 1;
        self.out.put(b"\n")
    }

    /// The key that ends a READ exactly at the end of a line gives an empty line, which $Y does not count.
    fn leave_line(&mut self) -> Res<()> {
        self.enter_line()?;
        if self.rows > 0 && self.st.x == 0 { self.out.put(b"\n")? }
        Ok(())
    }

    fn wrap(&mut self) -> Res<()> {
        self.st.x = 0;
        self.st.down(1);
        self.out.put(b"\n")
    }

    /// Puts the cursor where $X and $Y say it is.
    fn place(&mut self) -> Res<()> { self.out.put(format!("\x1b[{};{}H", self.st.y + 1, self.st.x + 1).as_bytes()) }

    /// One character of a WRITE while a filter is on. `held`: an escape sequence of the same string has begun in the last two
    /// columns; from then on YottaDB starts new lines in $X and $Y, but does not send the line breaks.
    fn filtered(&mut self, c: u8, held: &mut bool) -> Res<()> {
        if self.st.wraps() && self.st.x >= self.st.width {
            if *held { self.st.x = 0; self.st.down(1) } else { self.wrap()? }
        }
        let st = &mut self.st;
        if self.filter_esc {
            let was = self.seq;
            self.seq = match (was, c) {
                (Seq::None, 27) => Seq::Start,
                (Seq::Start, b'[') => Seq::Csi,
                (Seq::Start | Seq::Inter, 0x20..=0x2f) => Seq::Inter,
                (Seq::Csi, 0x20..=0x3f) => Seq::Csi,
                _ => Seq::None,
            };
            if self.seq == Seq::Start && st.x >= st.width - 2 { *held = true }
            if was != Seq::None || c == 27 { return self.out.put(&[c]) }
        }
        if self.filter_chars && (c < 32 || c == 127) {
            match c {
                8 => st.x = (st.x - 1).max(0),
                10 => st.down(1),
                12 => (st.x, st.y) = (0, 0),
                13 => st.x = 0,
                _ => {}
            }
            return self.out.put(&[c]);
        }
        self.st.x += 1;
        self.out.put(&[c])
    }

    /// FILTER=ESCAPES or CHARACTERS, or either with NO in front. Only the first letters are looked at.
    fn set_filter(&mut self, v: &[u8]) {
        let v = v.to_ascii_uppercase();
        let (on, v) = match v.strip_prefix(b"NO") { Some(w) => (false, w), None => (true, &v[..]) };
        if v.starts_with(b"ESC") {
            self.filter_esc = on;
            if !on { self.seq = Seq::None }
        } else if v.starts_with(b"CHAR") {
            self.filter_chars = on
        } else {
            let _ = self.out.put(b"%YDB-I-TTINVFILTER, Invalid FILTER argument\n");
        }
    }

    fn set_term(&mut self, v: &[u8]) {
        self.usual_term = v.is_empty();
        self.term = set_of(if v.is_empty() { &USUAL } else { v });
    }

    fn set_one(&mut self, p: &Par) -> Res<()> {
        match p.key {
            "WIDTH" => { let w = positive(p)?; self.st.set_width(w) }
            "LENGTH" => self.st.set_length(p)?,
            "WRAP" => self.st.wrap = true,
            "NOWRAP" => self.st.wrap = false,
            "EXCEPTION" => self.st.exception = p.bytes(),
            "ECHO" => self.echo = true,
            "NOECHO" => self.echo = false,
            "ESCAPE" => self.escape = true,
            "NOESCAPE" => self.escape = false,
            "PASTHRU" => self.pasthru = true,
            "NOPASTHRU" => self.pasthru = false,
            "CONVERT" => self.convert = true,
            "NOCONVERT" => self.convert = false,
            "CENABLE" => self.cenable = true,
            "NOCENABLE" => self.cenable = false,
            "CTRAP" => self.ctrap = p.bytes().iter().filter(|c| **c < 32).fold(0, |m, c| m | 1 << c),
            "TERMINATOR" => self.set_term(&p.bytes()),
            "NOTERMINATOR" => { self.usual_term = false; self.term = [false; 256] }
            "FILTER" => self.set_filter(&p.bytes()),
            "NOFILTER" => (self.filter_chars, self.filter_esc, self.seq) = (false, false, Seq::None),
            "TYPEAHEAD" => self.typeahead = true,
            "NOTYPEAHEAD" => self.typeahead = false,
            "EDITING" => self.editing = true,
            "NOEDITING" => self.editing = false,
            "INSERT" => self.insert = true,
            "NOINSERT" => self.insert = false,
            "TTSYNC" => self.ttsync = true,
            "NOTTSYNC" => self.ttsync = false,
            "HOSTSYNC" => self.hostsync = true,
            "NOHOSTSYNC" => self.hostsync = false,
            "READSYNC" => self.readsync = true,
            "NOREADSYNC" => self.readsync = false,
            "FLUSH" => self.line.reading(false, true),
            "X" => {
                self.st.x = p.int()?.max(0);
                if self.st.wraps() && self.st.x > self.st.width {
                    self.st.down(self.st.x / self.st.width);
                    self.st.x %= self.st.width;
                }
                self.place()?
            }
            "Y" => {
                let y = p.int()?.max(0);
                self.st.y = if self.st.length > 0 { y % self.st.length } else { y };
                self.place()?
            }
            "CLEARSCREEN" => self.out.put(b"\x1b[J")?,
            "ERASELINE" => self.out.put(b"\x1b[K")?,
            "UPSCROLL" => { self.st.down(1); self.place()? }
            "DOWNSCROLL" if self.st.y > 0 => { self.st.y -= 1; self.place()? }
            _ => {}
        }
        Ok(())
    }

    /// Runs `f` with the keyboard given to READ.
    pub fn with_keys<T>(&mut self, f: impl FnOnce(&mut Term) -> Res<T>) -> Res<T> {
        self.out.flush()?;
        self.line.reading(true, !self.typeahead);
        let r = f(self);
        self.line.reading(false, false);
        self.out.flush()?;
        r
    }

    /// A key, or how waiting for it ended. Errors are Ctrl-C and trapped characters.
    pub fn key(&mut self, lim: &Limit) -> Res<Result<u8, Got>> {
        match self.line.next(lim) {
            Ok(c) if self.trapped(c) => Err(MErr::with(codes::CTRAP, c.to_string())),
            Err(Got::Interrupt) if self.line.trapped() => Err(MErr::with(codes::CTRAP, "3")),
            Err(Got::Interrupt) => Err(MErr::new(codes::CTRLC)),
            Err(Got::Eof) => { self.st.at_eof(); Err(MErr::new(codes::IOEOF)) }
            k => Ok(k),
        }
    }

    /// The rest of an escape sequence after ESC. Bad ones and those cut off by time come back as far as they went.
    pub fn sequence(&mut self, lim: &Limit) -> Res<(Vec<u8>, Seqs)> {
        #[derive(Clone, Copy)]
        enum At { Esc, Csi, Mid, Ss3, Inter }
        let (mut s, mut at) = (vec![27], At::Esc);
        loop {
            let Ok(c) = self.key(lim)? else { return Ok((s, Seqs::Cut)) };
            s.push(c);
            at = match (at, c) {
                (At::Esc, b'[') => At::Csi,
                (At::Esc, b'O') => At::Ss3,
                (At::Esc | At::Inter, 0x20..=0x2f) => At::Inter,
                (At::Csi, 0x30..=0x3f) => At::Csi,
                (At::Csi | At::Mid, 0x20..=0x2f) => At::Mid,
                (At::Esc | At::Inter, 0x30..=0x7e) | (At::Csi | At::Mid | At::Ss3, 0x40..=0x7e) => return Ok((s, Seqs::Good)),
                _ => return Ok((s, Seqs::Bad)),
            };
        }
    }

    /// READ v and READ v#n without EDITING.
    fn read_plain(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> {
        let mut got = vec![];
        let max = count.map_or(m_value::MAX_STRING, |n| n as usize);
        self.rows = 0;
        while got.len() < max {
            let Ok(c) = self.key(lim)? else {
                self.enter_line()?;
                self.st.ended(b"");
                return Ok((got, false));
            };
            if self.escape && c == 27 {
                let in_time = self.end_sequence(lim)?;
                self.leave_line()?;
                return Ok((got, in_time));
            }
            if self.is_term(c) { self.leave_line()?; self.st.ended(&[c]); return Ok((got, true)) }
            if c == 127 && !self.pasthru { self.rub_out(&mut got)?; continue }
            let c = self.upper(c);
            got.push(c);
            self.enter_line()?;
            self.echo(c)?;
        }
        self.st.ended(b"");
        Ok((got, true))
    }

    fn rub_out(&mut self, got: &mut Vec<u8>) -> Res<()> {
        // At the left edge the erased character stands at the end of the line above, out of reach.
        if got.is_empty() || (self.echo && self.st.x == 0) { return Ok(()) }
        got.pop();
        if !self.echo { return Ok(()) }
        self.st.x -= 1;
        self.out.put(b"\x08 \x08")
    }

    /// READ ends with an escape sequence. False if time ran out inside it.
    pub fn end_sequence(&mut self, lim: &Limit) -> Res<bool> {
        let (s, how) = self.sequence(lim)?;
        self.st.ended(&s);
        if matches!(how, Seqs::Bad) { self.st.za = 2 }
        Ok(!matches!(how, Seqs::Cut))
    }

    fn read_editing(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> {
        self.out.put(b"\x1b[?1h\x1b=")?;
        let mut e = Edit::new(self, None);
        let r = e.run(count.map_or(m_value::MAX_STRING, |n| n as usize), lim);
        let len = e.len();
        let w = self.st.width;
        let st = &mut self.st;
        st.x += len;
        let full = st.wraps() && st.x >= w;
        if full { st.down(st.x / w); st.x %= w }
        self.out.put(b"\x1b[?1l\x1b>")?;
        if full && self.st.x == 0 && matches!(r, Ok((_, true))) { self.out.put(b"\n")? }
        let r = r?;
        self.last = r.0.clone();
        Ok(r)
    }

    pub fn last(&self) -> &[u8] { &self.last }
    pub fn inserting(&self) -> bool { self.insert }
    pub fn escapes(&self) -> bool { self.escape }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seqs { Good, Bad, Cut }

impl Dev for Term {
    fn st(&self) -> &State { &self.st }
    fn st_mut(&mut self) -> &mut State { &mut self.st }
    fn as_term(&mut self) -> Option<&mut Term> { Some(self) }
    fn reopen(&mut self, ps: &[Par], _lim: &Limit) -> Res<bool> {
        self.open = true;
        self.use_dev(ps)?;
        Ok(true)
    }

    fn use_dev(&mut self, ps: &[Par]) -> Res<()> {
        for p in ps { self.set_one(p)? }
        self.line.ctrl_c(self.cenable, self.trapped(3));
        Ok(())
    }

    fn write(&mut self, mut b: &[u8]) -> Res<()> {
        if b.is_empty() { return Ok(()) } // also beyond the margin
        if self.filter_chars || self.filter_esc {
            let mut held = false;
            for c in b { self.filtered(*c, &mut held)? }
            return Ok(());
        }
        while self.st.wraps() && self.st.x + b.len() as i64 > self.st.width {
            let n = (self.st.width - self.st.x).max(0) as usize;
            self.out.put(&b[..n])?;
            self.wrap()?;
            b = &b[n..];
        }
        self.st.x += b.len() as i64;
        self.out.put(b)
    }

    fn newline(&mut self) -> Res<()> { self.wrap() }

    fn page(&mut self) -> Res<()> {
        self.out.put(format!("\x1b[{};1H\x1b[1;1H\x1b[J", self.st.y + 1).as_bytes())?;
        (self.st.x, self.st.y) = (0, 0);
        Ok(())
    }

    fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> {
        self.st.za = 0;
        self.with_keys(|t| if t.editing && t.echo { t.read_editing(count, lim) } else { t.read_plain(count, lim) })
    }

    fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)> {
        self.st.za = 0;
        self.with_keys(|t| {
            let Ok(c) = t.key(lim)? else { t.st.zb.clear(); return Ok((-1, false)) };
            if t.escape && c == 27 {
                let in_time = t.end_sequence(lim)?;
                t.st.za = 0;
                return Ok((27, in_time));
            }
            if t.is_term(c) { t.st.ended(&[c]); return Ok((c as i64, true)) }
            t.st.zb.clear();
            let c = t.upper(c);
            t.echo(c)?;
            Ok((c as i64, true))
        })
    }

    fn flush(&mut self) -> Res<()> { self.out.flush() }
    fn close(&mut self, ps: &[Par]) -> Res<Closed> {
        self.use_dev(ps)?;
        self.open = false;
        self.out.flush()?;
        Ok(Closed::Kept)
    }

    fn show(&self) -> Vec<Vec<u8>> {
        if !self.open { return vec![b"CLOSED ".to_vec()] }
        let mut s = String::from("OPEN TERMINAL ");
        let mut add = |on: bool, t: &str| if on { s.push_str(t); s.push(' ') };
        add(!self.cenable, "NOCENABLE");
        add(self.ctrap != 0, &format!("CTRA={}", list_of(|c| self.trapped(c))));
        add(!self.echo, "NOECHO");
        add(true, if self.pasthru { "PAST" } else { "NOPAST" });
        add(!self.escape, "NOESCA");
        add(true, if self.readsync { "READS" } else { "NOREADONLY" });
        add(true, if self.typeahead { "TYPE" } else { "NOTY" });
        add(!self.st.wrap, "NOWRAP");
        add(!self.usual_term, &format!("TERM={}", list_of(|c| self.is_term(c))));
        add(true, &format!("WIDTH={} LENG={}", if self.st.width == 0 { 255 } else { self.st.width }, self.st.length));
        match (self.filter_chars, self.filter_esc) {
            (true, true) => add(true, "FIL=(CHARACTERS, ESCAPES)"),
            (true, false) => add(true, "FIL=CHARACTERS"),
            (false, true) => add(true, "FIL=ESCAPES"),
            _ => {}
        }
        add(self.editing, "ED");
        add(true, if self.ttsync { "TTSYNC" } else { "NOTTSYNC" });
        add(true, if self.hostsync { "HOSTSYNC" } else { "NOHOSTSYNC" });
        add(self.convert, "CONVERT");
        let mut b = s.into_bytes();
        if !self.st.exception.is_empty() { b.extend_from_slice(&[b"EXCE=\"", &self.st.exception[..], b"\""].concat()) }
        vec![b]
    }
}

