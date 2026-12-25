//! Disk files and the null device.

use super::codes;
use super::out::Stdout;
use super::params::Par;
use super::queue::{Got, Limit, Queue};
use super::record::{Raw, Rec};
use super::state::{Closed, Dev, State};
use m_value::{MErr, Res};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub struct Disk {
    file: Option<File>,
    path: PathBuf,
    /// Where the file is once `wbuf` is written.
    pos: u64,
    wbuf: Vec<u8>,
    follow: bool,
}

impl Disk {
    fn file(&mut self) -> Res<&mut File> { self.file.as_mut().ok_or(MErr::new(codes::IONOTOPEN)) }

    fn seek(&mut self, to: SeekFrom) -> Res<()> {
        self.flush()?;
        self.pos = self.file()?.seek(to).map_err(|e| codes::sys(&e))?;
        Ok(())
    }
}

impl Raw for Disk {
    fn put(&mut self, b: &[u8]) -> Res<()> {
        self.wbuf.extend_from_slice(b);
        if self.wbuf.len() > 32 << 10 { self.flush() } else { Ok(()) }
    }

    fn more(&mut self, buf: &mut Vec<u8>, lim: &Limit) -> Res<Got> {
        let follow = self.follow;
        loop {
            let old = buf.len();
            buf.resize(old + (32 << 10), 0);
            let n = self.file()?.read(&mut buf[old..]);
            buf.truncate(old + *n.as_ref().unwrap_or(&0));
            match n {
                Ok(0) if !follow => return Ok(Got::Eof),
                Ok(0) if lim.stopped() => return Ok(Got::Interrupt),
                Ok(0) if lim.over() => return Ok(Got::Timeout),
                Ok(0) => std::thread::sleep(lim.slice().min(std::time::Duration::from_millis(50))),
                Ok(n) => { self.pos += n as u64; return Ok(Got::Data) }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(codes::sys(&e)),
            }
        }
    }

    fn flush(&mut self) -> Res<()> {
        if self.wbuf.is_empty() { return Ok(()) }
        let b = std::mem::take(&mut self.wbuf);
        self.file()?.write_all(&b).map_err(|e| codes::sys(&e))?;
        self.pos += b.len() as u64;
        Ok(())
    }

    fn shared(&mut self, unread: usize) -> Res<bool> {
        if unread > 0 { self.seek(SeekFrom::Current(-(unread as i64)))? }
        Ok(true)
    }
    fn is_file(&self) -> bool { true }
}

pub struct FileDev { rec: Rec<Disk> }

fn has(ps: &[Par], k: &str) -> bool { ps.iter().any(|p| p.key == k) }

/// SEEK="n", "+n" or "-n".
fn seek_to(p: &Par) -> Res<SeekFrom> {
    let v = p.bytes();
    let bad = || MErr::with(codes::SDSEEKERR, [b"SEEK value ", &v[..], b" invalid."].concat());
    let s = std::str::from_utf8(&v).map_err(|_| bad())?;
    let n: i64 = s.parse().map_err(|_| bad())?;
    Ok(if s.starts_with(['+', '-']) { SeekFrom::Current(n) } else { SeekFrom::Start(n as u64) })
}

impl FileDev {
    pub fn open(name: &[u8], path: &Path, ps: &[Par]) -> Res<FileDev> {
        let readonly = has(ps, "READONLY");
        let modes = modes(ps)?;
        // Windows would answer "permission denied".
        if path.is_dir() { return Err(codes::open_fail(name, &io::ErrorKind::IsADirectory.into())) }
        let file = open_file(path, ps, readonly).map_err(|e| codes::open_fail(name, &e))?;
        if let Some(m) = modes.filter(|_| !readonly) { protect(path, m) }
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let mut d = FileDev { rec: Rec::new(Disk { file: Some(file), path, pos: 0, wbuf: vec![], follow: false }) };
        d.rec.readonly = readonly;
        d.set_open(ps)?;
        Ok(d)
    }

    fn set_open(&mut self, ps: &[Par]) -> Res<()> {
        for p in ps {
            if self.rec.set(p)? { continue }
            match p.key {
                "FOLLOW" => self.rec.raw.follow = true,
                "NOFOLLOW" => self.rec.raw.follow = false,
                "APPEND" => self.rec.raw.seek(SeekFrom::End(0))?,
                "SEEK" => self.seek(p)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn settle(&mut self) -> Res<()> {
        let unread = self.rec.unused();
        self.rec.raw.shared(unread)?;
        self.rec.raw.flush()
    }

    /// Relative places count from the next character to be read, and going too far ends at the end or the beginning.
    fn seek(&mut self, p: &Par) -> Res<()> {
        let to = seek_to(p)?;
        self.settle()?;
        let raw = &mut self.rec.raw;
        let end = raw.file()?.metadata().map_err(|e| codes::sys(&e))?.len();
        let at = match to {
            SeekFrom::Current(n) => raw.pos.saturating_add_signed(n),
            SeekFrom::Start(n) => n,
            SeekFrom::End(_) => end,
        };
        raw.seek(SeekFrom::Start(at.min(end)))?;
        self.rec.moved();
        Ok(())
    }

    fn truncate(&mut self) -> Res<()> {
        if self.rec.readonly { return Err(MErr::new(codes::DEVICEREADONLY)) }
        self.settle()?;
        let raw = &mut self.rec.raw;
        let at = raw.pos;
        raw.file()?.set_len(at).map_err(|e| codes::sys(&e))?;
        let (x, y) = (self.rec.st.x, self.rec.st.y);
        self.rec.moved();
        (self.rec.st.x, self.rec.st.y, self.rec.st.zeof) = (x, y, true);
        Ok(())
    }

    fn rewind(&mut self) -> Res<()> {
        self.settle()?;
        self.rec.raw.seek(SeekFrom::Start(0))?;
        self.rec.moved();
        Ok(())
    }

    /// DELETE, RENAME and REPLACE of CLOSE. New names are full paths already.
    fn remove(&mut self, p: &Par) -> Res<()> {
        let from = &self.rec.raw.path;
        if p.key == "DELETE" { return std::fs::remove_file(from).map_err(|e| codes::sys(&e)) }
        let to = super::fs::to_path(&p.bytes());
        if p.key == "RENAME" && to.exists() { return Err(codes::sys(&io::ErrorKind::AlreadyExists.into())) }
        std::fs::rename(from, to).map_err(|e| codes::sys(&e))
    }
}

fn open_file(path: &Path, ps: &[Par], readonly: bool) -> io::Result<File> {
    let fresh = has(ps, "NEWVERSION") || has(ps, "TRUNCATE");
    let mut o = OpenOptions::new();
    o.read(true);
    if !readonly { o.create(true); }
    if !readonly || fresh { o.write(true).truncate(fresh); }
    o.open(path)
}

/// Access rights from OWNER, GROUP and WORLD; None if none is given.
fn modes(ps: &[Par]) -> Res<Option<u32>> {
    let mut mode = 0o644;
    let mut given = false;
    for p in ps {
        let shift = match p.key { "OWNER" => 6, "GROUP" => 3, "WORLD" => 0, "SYSTEM" => 9, _ => continue };
        let mut m = 0;
        for c in p.bytes().to_ascii_uppercase() {
            m |= match c { b'R' => 4, b'W' => 2, b'X' => 1, _ => return Err(MErr::new(codes::DEVPARPROT)) };
        }
        if shift == 9 { continue }
        mode = mode & !(7 << shift) | m << shift;
        given = true;
    }
    Ok(given.then_some(mode))
}

#[cfg(unix)]
fn protect(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
}
/// Windows has no such rights.
#[cfg(not(unix))]
fn protect(_: &Path, _: u32) {}

impl Dev for FileDev {
    fn st(&self) -> &State { &self.rec.st }
    fn cut(&self) -> i64 { self.rec.cut() }
    fn st_mut(&mut self) -> &mut State { &mut self.rec.st }

    fn reopen(&mut self, ps: &[Par], _lim: &Limit) -> Res<bool> {
        if self.rec.raw.file.is_none() {
            let file = open_file(&self.rec.raw.path, ps, has(ps, "READONLY")).map_err(|e| codes::sys(&e))?;
            self.rec.raw.file = Some(file);
            let pos = self.rec.raw.pos;
            self.rec.raw.seek(SeekFrom::Start(pos))?;
            self.rec.readonly = has(ps, "READONLY");
            self.set_open(ps)?;
        }
        for p in ps {
            match p.key {
                "REWIND" => self.rewind()?,
                "READONLY" => self.rec.readonly = true,
                "EXCEPTION" => self.rec.st.exception = p.bytes(),
                _ => {}
            }
        }
        Ok(true)
    }

    fn use_dev(&mut self, ps: &[Par]) -> Res<()> {
        for p in ps {
            if self.rec.set(p)? { continue }
            match p.key {
                "REWIND" => self.rewind()?,
                "SEEK" => self.seek(p)?,
                "TRUNCATE" => self.truncate()?,
                "FOLLOW" => self.rec.raw.follow = true,
                "NOFOLLOW" => self.rec.raw.follow = false,
                _ => {}
            }
        }
        Ok(())
    }

    fn write(&mut self, b: &[u8]) -> Res<()> { self.rec.write(b) }
    fn newline(&mut self) -> Res<()> { self.rec.newline() }
    fn page(&mut self) -> Res<()> { self.rec.page() }
    fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> { self.rec.read(count, lim) }
    fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)> { self.rec.read_char(lim) }
    fn flush(&mut self) -> Res<()> { if self.rec.raw.file.is_some() { self.rec.raw.flush() } else { Ok(()) } }

    fn close(&mut self, ps: &[Par]) -> Res<Closed> {
        if self.rec.raw.file.is_none() { return Ok(Closed::Kept) }
        let done = self.rec.finish();
        let unread = self.rec.unused();
        let kept = has(ps, "NODESTROY");
        if kept { self.rec.raw.shared(unread)?; }
        self.rec.raw.file = None;
        done?;
        for p in ps.iter().filter(|p| matches!(p.key, "DELETE" | "RENAME" | "REPLACE")) {
            self.remove(p)?;
        }
        if !kept { return Ok(Closed::Gone) }
        self.rec.moved_keep();
        Ok(Closed::Kept)
    }

    fn show(&self) -> Vec<Vec<u8>> {
        if self.rec.raw.file.is_none() { return vec![b"CLOSED ".to_vec()] }
        vec![[b"OPEN RMS ", self.rec.shape(self.rec.sized).as_bytes(), &self.rec.exce()].concat()]
    }
}

impl Rec<Disk> {
    /// CLOSE dev:NODESTROY. That $ZEOF becomes 1 is what YottaDB does.
    fn moved_keep(&mut self) {
        let (x, y) = (self.st.x, self.st.y);
        self.moved();
        (self.st.x, self.st.y, self.st.zeof) = (x, y, true);
        self.st.device.clear();
        self.st.ended(b"");
    }
}

/// "/dev/null": takes everything and has nothing.
pub struct Null { st: State, past: bool }

impl Null {
    pub fn new() -> Null { Null { st: State::new(255, 66), past: false } }
    fn nothing(&mut self) -> Res<()> {
        if self.past { self.st.za = 9; return Err(MErr::new(codes::IOEOF)) }
        self.past = true;
        (self.st.x, self.st.zeof) = (0, true);
        self.st.down(1);
        Ok(())
    }
}

impl Dev for Null {
    fn st(&self) -> &State { &self.st }
    fn st_mut(&mut self) -> &mut State { &mut self.st }
    fn reopen(&mut self, ps: &[Par], _: &Limit) -> Res<bool> {
        *self = Null::new();
        self.use_dev(ps)?;
        Ok(true)
    }
    fn use_dev(&mut self, ps: &[Par]) -> Res<()> {
        for p in ps {
            match p.key {
                "WIDTH" => { let w = super::state::positive(p)?; self.st.set_width(w) }
                "LENGTH" => self.st.set_length(p)?,
                "NOWRAP" => self.st.wrap = false,
                "WRAP" => self.st.wrap = true,
                "EXCEPTION" => self.st.exception = p.bytes(),
                "X" => self.st.x = p.int()?.max(0),
                "Y" => self.st.y = p.int()?.max(0),
                _ => {}
            }
        }
        Ok(())
    }
    fn write(&mut self, b: &[u8]) -> Res<()> {
        self.st.x += b.len() as i64;
        if self.st.wraps() && self.st.x > self.st.width {
            self.st.down((self.st.x - 1) / self.st.width);
            self.st.x = (self.st.x - 1) % self.st.width + 1;
        }
        Ok(())
    }
    fn newline(&mut self) -> Res<()> { self.st.x = 0; self.st.down(1); Ok(()) }
    fn page(&mut self) -> Res<()> { (self.st.x, self.st.y) = (0, 0); Ok(()) }
    fn read(&mut self, _: Option<i64>, _: &Limit) -> Res<(Vec<u8>, bool)> { self.nothing().map(|_| (vec![], true)) }
    fn read_char(&mut self, _: &Limit) -> Res<(i64, bool)> { self.nothing().map(|_| (-1, true)) }
    fn flush(&mut self) -> Res<()> { Ok(()) }
    fn close(&mut self, _: &[Par]) -> Res<Closed> { Ok(Closed::Gone) }
    fn show(&self) -> Vec<Vec<u8>> { vec![b"OPEN ".to_vec()] }
}

/// The process's standard input and output when they are not a terminal: device 0. Each side has its own cursor; $X and $Y
/// are those of the output.
pub struct Std { input: Rec<Input>, output: Rec<Output>, kinds: [&'static str; 2],
    /// READ was tried after the end had been reported.
    done: bool }

pub enum Input { Queue(Queue), File(File), Nothing }
pub enum Output { Stdout(Stdout, bool), File(File, Vec<u8>), Nothing }

impl Raw for Input {
    fn put(&mut self, _: &[u8]) -> Res<()> { Ok(()) }
    fn flush(&mut self) -> Res<()> { Ok(()) }
    fn more(&mut self, buf: &mut Vec<u8>, lim: &Limit) -> Res<Got> {
        match self {
            Input::Queue(q) => Ok(q.take(buf, lim)),
            Input::Nothing => Ok(Got::Eof),
            Input::File(f) => {
                let mut b = vec![0; 32 << 10];
                let n = f.read(&mut b).map_err(|e| codes::sys(&e))?;
                buf.extend_from_slice(&b[..n]);
                Ok(if n == 0 { Got::Eof } else { Got::Data })
            }
        }
    }
}

impl Raw for Output {
    fn put(&mut self, b: &[u8]) -> Res<()> {
        match self {
            Output::Stdout(o, _) => o.put(b),
            Output::File(_, w) => { w.extend_from_slice(b); if w.len() > 32 << 10 { self.flush() } else { Ok(()) } }
            Output::Nothing => Ok(()),
        }
    }
    fn more(&mut self, _: &mut Vec<u8>, _: &Limit) -> Res<Got> { Ok(Got::Eof) }
    fn flush(&mut self) -> Res<()> {
        match self {
            Output::Stdout(o, _) => o.flush(),
            Output::File(f, w) => { let b = std::mem::take(w); f.write_all(&b).map_err(|e| codes::sys(&e)) }
            Output::Nothing => Ok(()),
        }
    }
    fn is_file(&self) -> bool { matches!(self, Output::Stdout(_, true) | Output::File(..)) }
}

fn kind(file: bool) -> &'static str { if file { "RMS" } else { "FIFO" } }

impl Std {
    pub fn new(input: Input, in_file: bool, output: Output) -> Std {
        let kinds = [kind(in_file), kind(output.is_file())];
        let (mut i, mut o) = (Rec::new(input), Rec::new(output));
        for r in [&mut i.st, &mut o.st] { r.wrap = false }
        (i.stream, o.stream) = (true, true);
        Std { input: i, output: o, kinds, done: false }
    }
    pub fn done(&self) -> bool { self.done }
}

impl Dev for Std {
    fn st(&self) -> &State { &self.output.st }
    fn cut(&self) -> i64 { self.output.cut() }
    fn st_mut(&mut self) -> &mut State { &mut self.output.st }
    fn st_in(&self) -> &State { &self.input.st }
    fn as_std(&mut self) -> Option<&mut Std> { Some(self) }
    fn use_dev(&mut self, ps: &[Par]) -> Res<()> {
        for p in ps {
            self.output.set(p)?;
            if !matches!(p.key, "X" | "Y") { self.input.set(p)?; }
        }
        Ok(())
    }
    fn write(&mut self, b: &[u8]) -> Res<()> { self.output.write(b) }
    fn newline(&mut self) -> Res<()> { self.output.newline() }
    fn page(&mut self) -> Res<()> { self.output.page() }
    fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> {
        self.output.raw.flush()?;
        self.done = self.input.past && self.input.st.exception.is_empty();
        self.input.read(count, lim)
    }
    fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)> {
        self.output.raw.flush()?;
        self.done = self.input.past && self.input.st.exception.is_empty();
        self.input.read_char(lim)
    }
    fn flush(&mut self) -> Res<()> { self.output.raw.flush() }
    fn close(&mut self, _: &[Par]) -> Res<Closed> { self.output.finish()?; Ok(Closed::Kept) }
    fn show(&self) -> Vec<Vec<u8>> {
        let part = |k: &str, r: String, e: Vec<u8>| [b"OPEN ", k.as_bytes(), b" ", r.as_bytes(), &e].concat();
        let out = |l: Vec<u8>| [b"0-out ", &l[..]].concat();
        vec![part(self.kinds[0], self.input.shape(self.input.sized), self.input.exce()),
            out(part(self.kinds[1], self.output.shape(self.output.sized), self.output.exce()))]
    }
}
