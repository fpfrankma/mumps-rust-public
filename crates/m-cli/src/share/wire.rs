//! What two programs say to each other. Numbers are little-endian.
//!
//! First the greeting, whose form stays the same in all versions. Caller: MAGIC, the caller's key, his VERSION (four bytes), a
//! `Want`. Host: MAGIC, the host's key, and 0, or 1 with a text (length in four bytes) that says why he refuses. A caller with a
//! wrong key hears nothing.
//!
//! Then frames both ways: kind (one byte), length (four bytes), so many bytes. A caller who wants to run something begins with
//! START.

use crate::program::Program;
use m_run::dev::Tty;
use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

pub const MAGIC: [u8; 8] = *b"m share\n";
/// Goes up whenever the frames change.
pub const VERSION: u32 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Want { Run = 1, Stop = 2 }

// From the caller.
pub const START: u8 = 1;
/// Standard input.
pub const INPUT: u8 = 2;
pub const INPUT_END: u8 = 3;
/// The command of a SYSTEM frame has ended: the number for $ZSYSTEM (eight bytes).
pub const DONE: u8 = 4;
/// Standard output takes no more: the system's error number (four bytes), 0 if there is none.
pub const BROKEN: u8 = 5;
// From the host.
pub const OUTPUT: u8 = 20;
/// For standard error.
pub const ERRORS: u8 = 21;
/// So many bytes of input (four bytes) have been read, and the caller may send as many more.
pub const TAKEN: u8 = 22;
/// ZSYSTEM: a folder and a command.
pub const SYSTEM: u8 = 23;
/// The job has ended with this exit code (four bytes). Nothing follows.
pub const EXIT: u8 = 24;

/// Input that may be on its way to a job that does not read.
pub const WINDOW: usize = 256 << 10;
/// Longest piece of input or output in one frame.
pub const PIECE: usize = 32 << 10;
/// No frame is longer than this. An environment and a command line are the longest things sent.
const LONGEST: usize = 64 << 20;

/// Several threads send. A frame is never torn apart.
#[derive(Clone)]
pub struct Sender(Arc<TcpStream>, Arc<Mutex<()>>);

/// The one thread that receives.
pub struct Receiver(Arc<TcpStream>);
impl Read for Receiver { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { (&*self.0).read(b) } }

/// Both ends share one socket. A copy made with `try_clone` would on Windows go to every child process, and the connection would
/// live as long as the child does: nobody would notice for so long that this process has died.
pub fn halves(s: TcpStream) -> (Sender, Receiver) {
    let s = Arc::new(s);
    (Sender(s.clone(), Arc::default()), Receiver(s))
}

impl Sender {
    /// Whoever else still has this socket, a device's thread for example, does not keep the connection.
    pub fn hang_up(&self) { let _ = self.0.shutdown(std::net::Shutdown::Both); }
    pub fn send(&self, kind: u8, b: &[u8]) -> io::Result<()> {
        let mut f = Vec::with_capacity(b.len() + 5);
        f.push(kind);
        f.extend((b.len() as u32).to_le_bytes());
        f.extend_from_slice(b);
        let _one = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        (&*self.0).write_all(&f)
    }
}

/// The next frame, or None at the end of the connection.
pub fn receive(from: &mut impl Read) -> io::Result<Option<(u8, Vec<u8>)>> {
    let mut head = [0; 5];
    if from.read(&mut head[..1])? == 0 { return Ok(None) }
    from.read_exact(&mut head[1..])?;
    let n = u32::from_le_bytes([head[1], head[2], head[3], head[4]]) as usize;
    Ok(Some((head[0], bytes(from, n)?)))
}
/// Memory is taken as the bytes arrive, not as somebody claims.
pub fn bytes(from: &mut impl Read, n: usize) -> io::Result<Vec<u8>> {
    if n > LONGEST { return Err(io::ErrorKind::InvalidData.into()) }
    let mut b = vec![];
    from.take(n as u64).read_to_end(&mut b)?;
    if b.len() == n { Ok(b) } else { Err(io::ErrorKind::UnexpectedEof.into()) }
}

/// A number of fixed size at the front of a frame; None if the frame is too short.
pub fn number<const N: usize>(b: &[u8]) -> Option<[u8; N]> { b.first_chunk().copied() }

// ---- START and SYSTEM: parts, each with its length before it ----

#[derive(Default)]
pub struct Parts(Vec<u8>);

impl Parts {
    pub fn put(&mut self, b: &[u8]) {
        self.0.extend((b.len() as u32).to_le_bytes());
        self.0.extend_from_slice(b);
    }
    fn number(&mut self, n: i64) { self.put(&n.to_le_bytes()) }
    pub fn name(&mut self, n: &OsStr) { self.put(&os_bytes(n)) }
    pub fn done(self) -> Vec<u8> { self.0 }
}

pub struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn get(&mut self) -> Option<&'a [u8]> {
        let (n, rest) = self.0.split_first_chunk()?;
        let (b, rest) = rest.split_at_checked(u32::from_le_bytes(*n) as usize)?;
        self.0 = rest;
        Some(b)
    }
    fn number(&mut self) -> Option<i64> { Some(i64::from_le_bytes(self.get()?.try_into().ok()?)) }
    fn flag(&mut self) -> Option<bool> { Some(self.number()? != 0) }
    pub fn name(&mut self) -> Option<OsString> { os_string(self.get()?) }
    fn many<T>(&mut self, mut one: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let n = self.number()?;
        (0..n).map(|_| one(self)).collect()
    }
}

#[cfg(windows)]
fn os_bytes(s: &OsStr) -> Vec<u8> { std::os::windows::ffi::OsStrExt::encode_wide(s).flat_map(u16::to_le_bytes).collect() }
#[cfg(windows)]
fn os_string(b: &[u8]) -> Option<OsString> {
    let w: Vec<u16> = b.chunks(2).map(|c| Some(u16::from_le_bytes(c.try_into().ok()?))).collect::<Option<_>>()?;
    Some(std::os::windows::ffi::OsStringExt::from_wide(&w))
}
#[cfg(unix)]
fn os_bytes(s: &OsStr) -> Vec<u8> { std::os::unix::ffi::OsStrExt::as_bytes(s).to_vec() }
#[cfg(unix)]
fn os_string(b: &[u8]) -> Option<OsString> { Some(std::os::unix::ffi::OsStringExt::from_vec(b.to_vec())) }

/// All that a program is, for the host to run it.
pub struct Start {
    pub process: u32,
    pub env: Vec<(OsString, OsString)>,
    pub program: Program,
}

impl Start {
    pub fn encode(&self) -> Vec<u8> {
        let (mut o, p) = (Parts::default(), &self.program);
        o.number(self.process as i64);
        o.number(self.env.len() as i64);
        for (n, v) in &self.env { o.name(n); o.name(v) }
        o.number(p.sql.is_some() as i64);
        o.put(p.sql.as_deref().unwrap_or("").as_bytes());
        o.number(p.run.is_some() as i64);
        for b in [p.run.as_deref().unwrap_or(b""), &p.cmdline, &p.prompt] { o.put(b) }
        o.number(p.dirs.len() as i64);
        for d in &p.dirs { o.name(d.as_os_str()) }
        o.name(p.dir.as_os_str());
        for f in [p.messages, p.on_disk[0], p.on_disk[1], p.tty.is_some()] { o.number(f as i64) }
        if let Some(t) = &p.tty {
            for n in [t.rows, t.cols, t.real as i64, t.name.is_some() as i64] { o.number(n) }
            o.put(t.name.as_deref().unwrap_or(b""));
        }
        o.done()
    }

    pub fn decode(b: &[u8]) -> Option<Start> {
        let mut r = Reader(b);
        let process = r.number()?.try_into().ok()?;
        let env = r.many(|r| Some((r.name()?, r.name()?)))?;
        let asks = r.flag()?;
        let sql = Some(String::from_utf8(r.get()?.to_vec()).ok()?).filter(|_| asks);
        let runs = r.flag()?;
        let run = Some(r.get()?.to_vec()).filter(|_| runs);
        let (cmdline, prompt) = (r.get()?.to_vec(), r.get()?.to_vec());
        let dirs = r.many(|r| Some(PathBuf::from(r.name()?)))?;
        let dir = PathBuf::from(r.name()?);
        let (messages, on_disk) = (r.flag()?, [r.flag()?, r.flag()?]);
        let tty = if r.flag()? { Some(terminal(&mut r)?) } else { None };
        Some(Start { process, env, program: Program { run, sql, cmdline, prompt, dirs, dir, messages, tty, on_disk } })
    }
}

fn terminal(r: &mut Reader) -> Option<Tty> {
    let (rows, cols, real, named) = (r.number()?, r.number()?, r.flag()?, r.flag()?);
    if [rows, cols].iter().any(|n| !(0..=1 << 20).contains(n)) { return None }
    Some(Tty { rows, cols, real, name: Some(r.get()?.to_vec()).filter(|_| named) })
}
