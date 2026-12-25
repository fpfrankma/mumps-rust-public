//! Devices made of lines or records: files, pipes, and the standard input and output when they are not a terminal.

use super::codes;
use super::params::Par;
use super::queue::{Got, Limit};
use super::state::State;
use m_value::{MErr, Res};

/// The bytes below a record device.
pub trait Raw {
    fn put(&mut self, b: &[u8]) -> Res<()>;
    /// Appends more input to `buf`, waiting for it if need be.
    fn more(&mut self, buf: &mut Vec<u8>, lim: &Limit) -> Res<Got>;
    fn flush(&mut self) -> Res<()>;
    /// A record is complete. Pipes and sockets hand it on at once.
    fn line_done(&mut self) -> Res<()> { Ok(()) }
    /// Reading and writing share one place in the file. `unread` bytes of input were fetched and not used.
    fn shared(&mut self, _unread: usize) -> Res<bool> { Ok(false) }
    /// A real file: `W #` is a line of its own there.
    fn is_file(&self) -> bool { false }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Last { Nothing, Read, Write }

pub struct Rec<R> {
    pub st: State,
    pub raw: R,
    pub fixed: bool,
    pub stream: bool,
    pub readonly: bool,
    pub writeonly: bool,
    /// Something other than the default was given for the record size.
    pub sized: bool,
    pub last: Last,
    /// The end was reported; the next READ is an error.
    pub past: bool,
    buf: Vec<u8>,
    at: usize,
}

/// YottaDB's record size when OPEN does not say.
pub const RECORD: i64 = 32767;

impl<R: Raw> Rec<R> {
    pub fn new(raw: R) -> Rec<R> {
        Rec { st: State::new(RECORD, 66), raw, fixed: false, stream: false, readonly: false, writeonly: false, sized: false,
            last: Last::Nothing, past: false, buf: vec![], at: 0 }
    }

    pub fn set_size(&mut self, p: &Par) -> Res<i64> {
        let n = p.int()?;
        if n <= 0 { return Err(MErr::new(codes::RMWIDTHPOS)) }
        if n > m_value::MAX_STRING as i64 { return Err(MErr::new(codes::RMWIDTHTOOBIG)) }
        self.sized = true;
        Ok(n)
    }

    /// Parameters all record devices share. False: not one of them.
    pub fn set(&mut self, p: &Par) -> Res<bool> {
        match p.key {
            "FIXED" => self.fixed = true,
            "NOFIXED" | "VARIABLE" => self.fixed = false,
            "STREAM" => self.stream = true,
            "NOSTREAM" => self.stream = false,
            "RECORDSIZE" => self.st.width = self.set_size(p)?,
            "WIDTH" => { let w = self.set_size(p)?; self.st.set_width(w) }
            "LENGTH" => self.st.set_length(p)?,
            "WRAP" => self.st.wrap = true,
            "NOWRAP" => self.st.wrap = false,
            "EXCEPTION" => self.st.exception = p.bytes(),
            "X" => self.st.x = p.int()?.max(0),
            "Y" => self.st.y = p.int()?.max(0),
            _ => return Ok(false),
        }
        Ok(true)
    }

    // ---- writing ----

    fn writing(&mut self) -> Res<()> {
        self.st.za = 0;
        if self.last == Last::Write { return Ok(()) }
        if self.readonly { return Err(MErr::new(codes::DEVICEREADONLY)) }
        if self.raw.shared(self.buf.len() - self.at)? {
            self.buf.clear();
            (self.at, self.past, self.st.zeof) = (0, false, false);
        }
        self.last = Last::Write;
        Ok(())
    }

    fn put(&mut self, b: &[u8]) -> Res<()> { self.raw.put(b).map_err(|e| self.st.failed(e)) }

    pub fn cut(&self) -> i64 { if self.stream && !self.st.wrap { 0 } else { self.st.width } }
    pub fn write(&mut self, mut b: &[u8]) -> Res<()> {
        self.st.fine();
        self.writing()?;
        let w = self.st.width;
        if !self.st.wrap && self.stream {
            self.st.x += b.len() as i64;
            return self.put(b);
        }
        while !b.is_empty() {
            if self.st.x >= w {
                if !self.st.wrap { return Ok(()) } // the rest does not fit into the record
                self.end_record()?;
            }
            let n = ((w - self.st.x) as usize).min(b.len());
            self.put(&b[..n])?;
            self.st.x += n as i64;
            b = &b[n..];
        }
        Ok(())
    }

    fn spaces(&mut self, n: i64) -> Res<()> { if n > 0 { self.put(&vec![b' '; n as usize]) } else { Ok(()) } }

    fn end_record(&mut self) -> Res<()> {
        if self.fixed { self.spaces(self.st.width - self.st.x)? } else { self.put(b"\n")? }
        self.st.x = 0;
        self.st.down(1);
        self.raw.line_done().map_err(|e| self.st.failed(e))
    }

    /// Unlike the other kinds of WRITE it leaves $DEVICE alone.
    pub fn newline(&mut self) -> Res<()> {
        self.writing()?;
        self.end_record()
    }

    pub fn page(&mut self) -> Res<()> {
        self.st.fine();
        self.writing()?;
        if self.st.x > 0 { self.end_record()? }
        self.put(b"\x0c")?;
        if self.fixed { self.spaces(self.st.width - 1)? } else if self.raw.is_file() { self.put(b"\n")? }
        (self.st.x, self.st.y) = (0, 0);
        Ok(())
    }

    /// Completes a record that was begun, as CLOSE does and the end of the program.
    pub fn finish(&mut self) -> Res<()> {
        if self.last == Last::Write && self.st.x > 0 && !(self.fixed && self.st.x >= self.st.width) { self.end_record()? }
        self.raw.flush().map_err(|e| self.st.failed(e))
    }

    // ---- reading ----

    fn reading(&mut self) -> Res<()> {
        if self.writeonly { return Err(MErr::new(codes::DEVICEWRITEONLY)) }
        if self.last == Last::Write {
            if self.raw.is_file() {
                if self.st.x > 0 { self.end_record()? }
                (self.st.x, self.st.y) = (0, 0);
            }
            self.raw.flush().map_err(|e| self.st.failed(e))?;
        }
        if self.past { return Err(MErr::new(codes::IOEOF)) }
        self.last = Last::Read;
        Ok(())
    }

    /// Nothing was read because there is nothing left. With an EXCEPTION this is an error at once.
    fn end_of_data(&mut self) -> Res<()> {
        self.st.at_eof();
        self.past = true;
        if self.st.exception.is_empty() { Ok(()) } else { Err(MErr::new(codes::IOEOF)) }
    }

    fn more(&mut self, lim: &Limit) -> Res<Got> {
        if self.at == self.buf.len() { self.buf.clear(); self.at = 0 }
        self.raw.more(&mut self.buf, lim).map_err(|e| self.st.failed(e))
    }

    pub fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> {
        self.reading()?;
        let (w, x) = (self.st.width, self.st.x);
        let max = match count {
            Some(n) => n.min(w - x).max(1),
            None if self.fixed && x < w => w - x,
            None => w,
        } as usize;
        let mut got = vec![];
        loop {
            let new = &self.buf[self.at..];
            let new = &new[..new.len().min(max - got.len())];
            let end = if self.fixed { None } else { new.iter().position(|c| *c == b'\n') };
            got.extend_from_slice(&new[..end.unwrap_or(new.len())]);
            self.at += end.map_or(new.len(), |i| i + 1);
            if end.is_some() {
                self.next_line(b"\n");
                return Ok((got, true));
            }
            if got.len() == max { break }
            match self.more(lim)? {
                Got::Data => {}
                Got::Interrupt => { self.unread(&got); return Err(MErr::new(codes::CTRLC)) }
                Got::Eof if got.is_empty() => { self.end_of_data()?; return Ok((got, true)) }
                Got::Eof => { self.count(got.len()); return Ok((got, true)) }
                Got::Timeout => { self.count(got.len()); return Ok((got, false)) }
            }
        }
        self.count(got.len());
        Ok((got, true))
    }

    /// So that the READ can start over after Ctrl-C.
    fn unread(&mut self, got: &[u8]) { self.buf.splice(..self.at, got.iter().copied()); self.at = 0 }

    fn next_line(&mut self, by: &[u8]) {
        self.st.fine();
        self.st.x = 0;
        self.st.down(1);
        self.st.ended(by);
    }

    /// The READ ended without a terminator: the cursor moves on, and past the record size into the next line.
    fn count(&mut self, n: usize) {
        self.st.fine();
        self.st.x += n as i64;
        if self.st.x >= self.st.width && (self.st.wrap || self.fixed) { self.next_line(b"") } else { self.st.ended(b"") }
    }

    pub fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)> {
        self.reading()?;
        while self.at == self.buf.len() {
            match self.more(lim)? {
                Got::Data => {}
                Got::Interrupt => return Err(MErr::new(codes::CTRLC)),
                Got::Eof => { self.end_of_data()?; return Ok((-1, true)) }
                Got::Timeout => { self.count(0); return Ok((-1, false)) }
            }
        }
        let c = self.buf[self.at];
        self.at += 1;
        if c == b'\n' && !self.fixed { self.next_line(b"\n") } else { self.count(1) }
        Ok((c as i64, true))
    }

    /// The place in the file was changed: forget what was read ahead.
    pub fn moved(&mut self) {
        self.buf.clear();
        (self.at, self.past, self.last) = (0, false, Last::Nothing);
        (self.st.x, self.st.y, self.st.zeof) = (0, 0, false);
    }
    pub fn unused(&self) -> usize { self.buf.len() - self.at }

    /// The words ZSHOW "D" uses for the shape of the records.
    pub fn shape(&self, sized: bool) -> String {
        let mut s = String::new();
        let mut add = |on: bool, t: &str| if on { s.push_str(t); s.push(' ') };
        add(self.fixed, "FIXED");
        add(self.stream, "STREAM");
        add(self.readonly, "READ");
        add(sized, &format!("REC={}", self.st.width));
        add(!self.st.wrap, "NOWRAP");
        s
    }
    pub fn exce(&self) -> Vec<u8> {
        if self.st.exception.is_empty() { vec![] } else { [b"EXCE=\"", &self.st.exception[..], b"\""].concat() }
    }
}
