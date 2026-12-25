//! The program as a guest: the host runs its job, and this process is its terminal.

use super::secret::{same, Address};
use super::wire::{self, bytes, halves, number, receive, Reader, Sender, Start, Want, MAGIC, PIECE, VERSION, WINDOW};
use m_run::dev::console;
use m_run::dev::{run_command, std_file};
use m_run::engine::lock;
use std::fs::File;
use std::io::{self, BufReader, ErrorKind, Read, Write};
use std::mem::ManuallyDrop;
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

const GONE: &str = "the program that had the database open has ended, and this one ends with it";

/// Why there is no connection.
pub enum No {
    /// Nobody is there, or not yet, or not any more: it is worth trying again.
    Nobody(String),
    Refused(String),
}

impl From<io::Error> for No { fn from(e: io::Error) -> No { No::Nobody(e.to_string()) } }

/// Calls the host of the database in `dir` and greets him.
pub fn call(dir: &Path, want: Want) -> Result<TcpStream, No> {
    let a = Address::read(dir).ok_or_else(|| No::Nobody("it does not say where".into()))?;
    // On this computer a call that is not taken at once will not be taken.
    let mut s = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, a.port).into(), Duration::from_secs(1))?;
    s.set_nodelay(true)?;
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.write_all(&[&MAGIC[..], &a.caller, &VERSION.to_le_bytes(), &[want as u8]].concat())?;
    let (mut magic, mut key, mut answer) = ([0; 8], [0; 16], [0]);
    s.read_exact(&mut magic)?;
    s.read_exact(&mut key)?;
    // Another program may have got the port of a host that is gone. It must not learn anything.
    if magic != MAGIC || !same(&key, &a.host) { return Err(No::Nobody("somebody else answers".into())) }
    s.read_exact(&mut answer)?;
    if answer != [0] {
        let mut n = [0; 4];
        s.read_exact(&mut n)?;
        let why = bytes(&mut s, u32::from_le_bytes(n) as usize)?;
        return Err(No::Refused(String::from_utf8_lossy(&why).into_owned()));
    }
    s.set_read_timeout(None)?;
    Ok(s)
}

/// Waits until the host has ended.
pub fn until_the_end(mut s: TcpStream) {
    let mut b = [0; 64];
    while s.read(&mut b).is_ok_and(|n| n > 0) {}
}

/// Runs the program on the host and gives its exit code.
pub fn run(s: TcpStream, start: &Start) -> Result<i32, String> {
    let tty = start.program.tty.as_ref();
    let here = Arc::new(Here { console: tty.is_some_and(|t| t.real), pretend: tty.is_some_and(|t| !t.real), away: AtomicBool::new(false) });
    if here.console { console::raw(true) }
    let code = here.talk(s, start);
    if here.console { console::raw(false) }
    match code {
        Ok(Some(n)) => Ok(n),
        // Whoever is killed hangs up without a word or, on Windows, with a reset.
        Ok(None) => Err(GONE.into()),
        Err(e) if matches!(e.kind(), ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted | ErrorKind::BrokenPipe | ErrorKind::UnexpectedEof) => Err(GONE.into()),
        Err(e) => Err(format!("the connection to the program that has the database open is lost ({e})")),
    }
}

/// This side's terminal.
struct Here {
    console: bool,
    pretend: bool,
    /// A command of ZSYSTEM has the console.
    away: AtomicBool,
}

/// How much more input the host wants.
type Room = Arc<(Mutex<usize>, Condvar)>;

impl Here {
    /// Does what the host says until the job has ended. None: the host has.
    fn talk(self: &Arc<Here>, s: TcpStream, start: &Start) -> io::Result<Option<i32>> {
        let (to, from) = halves(s);
        to.send(wire::START, &start.encode())?;
        let room: Room = Arc::new((Mutex::new(WINDOW), Condvar::new()));
        let (me, to2, room2) = (self.clone(), to.clone(), room.clone());
        // A query has no use for input, which may be meant for whoever comes next.
        if start.program.sql.is_none() {
            std::thread::Builder::new().name("keys".into()).stack_size(256 << 10).spawn(move || me.forward(&to2, &room2))?;
        }
        let mut from = BufReader::with_capacity(PIECE, from);
        // Rust's own standard output refuses bytes that are not UTF-8 on a console.
        let mut out = ManuallyDrop::new(std_file(1));
        while let Some((kind, b)) = receive(&mut from)? {
            match kind {
                wire::OUTPUT => show(&mut out, &b, &to)?,
                wire::ERRORS => { let _ = io::stderr().write_all(&b); }
                wire::TAKEN => {
                    *lock(&room.0) += number(&b).map_or(0, u32::from_le_bytes) as usize;
                    room.1.notify_all();
                }
                wire::SYSTEM => {
                    let (command, dir) = command(&b).ok_or(ErrorKind::InvalidData)?;
                    let (me, to) = (self.clone(), to.clone());
                    // What is typed meanwhile is echoed meanwhile, so this thread goes on listening.
                    std::thread::Builder::new().name("system".into()).spawn(move || me.system(&command, &dir, &to))?;
                }
                wire::EXIT => return Ok(Some(number(&b).map_or(1, i32::from_le_bytes))),
                _ => return Err(ErrorKind::InvalidData.into()),
            }
        }
        Ok(None)
    }

    /// Standard input, as fast as the host takes it.
    fn forward(&self, to: &Sender, room: &Room) {
        let mut from = ManuallyDrop::new(std_file(0));
        let mut b = vec![0; PIECE];
        loop {
            let n = match self.read(&mut from, &mut b) {
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                r => r.unwrap_or(0),
            };
            if n == 0 { let _ = to.send(wire::INPUT_END, &[]); return }
            let mut left = lock(&room.0);
            while *left < n { left = room.1.wait(left).unwrap_or_else(PoisonError::into_inner) }
            *left -= n;
            drop(left);
            if to.send(wire::INPUT, &b[..n]).is_err() { return }
        }
    }
    fn read(&self, from: &mut File, b: &mut [u8]) -> io::Result<usize> {
        if !self.console { return from.read(b) }
        while self.away.load(SeqCst) || !console::ready(50) { if self.away.load(SeqCst) { std::thread::sleep(Duration::from_millis(30)) } }
        console::read(from, b)
    }

    fn system(&self, command: &[u8], dir: &Path, to: &Sender) {
        if self.console { self.away.store(true, SeqCst); console::raw(false) }
        let n = run_command(command, dir, self.pretend);
        if self.console { self.away.store(false, SeqCst); console::raw(true) }
        let _ = to.send(wire::DONE, &n.to_le_bytes());
    }
}

/// Writes output. That this fails is for the M program to know, not for us.
fn show(out: &mut File, b: &[u8], to: &Sender) -> io::Result<()> {
    match out.write_all(b) {
        Ok(()) => Ok(()),
        Err(e) => to.send(wire::BROKEN, &e.raw_os_error().unwrap_or(0).to_le_bytes()),
    }
}

/// The parts of a SYSTEM frame.
fn command(b: &[u8]) -> Option<(Vec<u8>, PathBuf)> {
    let mut r = Reader(b);
    let dir = PathBuf::from(r.name()?);
    Some((r.get()?.to_vec(), dir))
}
