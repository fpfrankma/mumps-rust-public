//! The program that has the database open, as others see it: it takes their calls and runs their jobs.

use super::secret::{same, Address};
use super::wire::{self, halves, receive, Parts, Sender, Start, Want, MAGIC, PIECE, VERSION, WINDOW};
use crate::program::{answer as answer_query, work};
use m_run::dev::{Devices, Far};
use m_run::engine::{lock, Halt, Why};
use m_run::{Engine, Env};
use std::collections::{BTreeSet, VecDeque};
use std::io::{self, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

/// A caller who does not say in this time what he wants is no `m`.
const GREETING: Duration = Duration::from_secs(5);
/// Jobs that are stopped have this long to end; then the process ends with them.
const LAST_WORDS: Duration = Duration::from_secs(10);

pub struct Host {
    eng: Arc<Engine>,
    dir: PathBuf,
    address: Address,
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    /// Connected programs, until they have hung up.
    guests: usize,
    /// Numbers of the terminals in use, where the system has no names for them.
    terminals: BTreeSet<u32>,
    /// Somebody wants everything here to end. Nobody else comes in.
    stopping: bool,
    /// This process is about to end. Nobody comes in, and nobody is here.
    closing: bool,
}

/// One connected program.
struct Guest<'a> { host: &'a Host }
impl Drop for Guest<'_> {
    fn drop(&mut self) { lock(&self.host.state).guests -= 1; self.host.changed.notify_all() }
}

struct Terminal<'a> { host: &'a Host, number: u32 }
impl Drop for Terminal<'_> { fn drop(&mut self) { lock(&self.host.state).terminals.remove(&self.number); } }

impl Host {
    /// From here on others can connect. The terminal number 0 is for this process's own program, if it has one to run.
    pub fn open(eng: Arc<Engine>, dir: &Path, own_program: bool) -> io::Result<Arc<Host>> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let address = Address::new(listener.local_addr()?.port())?;
        let state = State { terminals: own_program.then_some(0).into_iter().collect(), ..State::default() };
        let host = Arc::new(Host { eng, dir: dir.to_path_buf(), address, state: Mutex::new(state), changed: Condvar::new() });
        let weak = Arc::downgrade(&host);
        std::thread::Builder::new().name("calls".into()).stack_size(128 << 10).spawn(move || answer(&listener, &weak))?;
        host.address.write(dir)?;
        Ok(host)
    }

    pub fn has_guests(&self) -> bool { lock(&self.state).guests > 0 }

    /// Returns when no program and no job is left, and from then on takes no calls. A server first waits until somebody stops it.
    pub fn wait(&self, server: bool) {
        let mut s = lock(&self.state);
        while server && !s.stopping { s = self.changed.wait(s).unwrap_or_else(PoisonError::into_inner) }
        while s.guests > 0 || !lock(&self.eng.jobs).is_empty() {
            s = self.changed.wait_timeout(s, Duration::from_millis(20)).unwrap_or_else(PoisonError::into_inner).0;
        }
        s.closing = true;
        drop(s);
        let _ = std::fs::remove_file(super::secret::path(&self.dir));
    }

    fn enter(&self) -> Option<Guest<'_>> {
        let mut s = lock(&self.state);
        if s.stopping || s.closing { return None }
        s.guests += 1;
        Some(Guest { host: self })
    }
    fn terminal(&self) -> Terminal<'_> {
        let mut s = lock(&self.state);
        let number = (0..).find(|n| !s.terminals.contains(n)).unwrap_or(0);
        s.terminals.insert(number);
        Terminal { host: self, number }
    }

    /// One call, from the greeting to the end of the connection. What goes wrong here is the caller's affair.
    fn serve(&self, mut s: TcpStream) -> io::Result<()> {
        s.set_nodelay(true)?;
        s.set_read_timeout(Some(GREETING))?;
        let Some((version, want)) = self.greeted(&mut s)? else { return Ok(()) };
        if version != VERSION {
            let why = format!("it is open in another version of m (that one speaks protocol {VERSION}, this one {version})");
            return s.write_all(&[&MAGIC[..], &self.address.host, &[1], &(why.len() as u32).to_le_bytes(), why.as_bytes()].concat());
        }
        let yes = [&MAGIC[..], &self.address.host, &[0]].concat();
        match want {
            w if w == Want::Run as u8 => {
                // Without an answer the caller tries again, and may then open the database himself.
                let Some(_guest) = self.enter() else { return Ok(()) };
                s.write_all(&yes)?;
                self.run(s)
            }
            w if w == Want::Stop as u8 => {
                s.write_all(&yes)?;
                self.stop();
                // The end of the connection tells the caller that all is over, so only the end of this process may close it.
                std::mem::forget(s);
                Ok(())
            }
            _ => Ok(()),
        }
    }
    /// The caller's version and wish. None: he does not have the key.
    fn greeted(&self, s: &mut TcpStream) -> io::Result<Option<(u32, u8)>> {
        let mut magic = [0; 8];
        s.read_exact(&mut magic)?;
        if magic != MAGIC { return Ok(None) }
        let (mut key, mut rest) = ([0; 16], [0; 5]);
        s.read_exact(&mut key)?;
        if !same(&key, &self.address.caller) { return Ok(None) }
        s.read_exact(&mut rest)?;
        Ok(Some((u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]), rest[4])))
    }

    fn run(&self, mut s: TcpStream) -> io::Result<()> {
        let Some((wire::START, b)) = receive(&mut s)? else { return Ok(()) };
        let Some(Start { process, env, mut program }) = Start::decode(&b) else { return Ok(()) };
        s.set_read_timeout(None)?;
        let (to, from) = halves(s);
        let mut from = BufReader::with_capacity(PIECE, from);
        let line = Arc::new(Line { to, state: Mutex::default(), news: Condvar::new(), halt: OnceLock::new() });
        if let Some(q) = &program.sql {
            let far = Remote(line.clone());
            let code = answer_query(&*self.eng.store, self.eng.new_job_id(), q, &mut far.output(), &mut far.errors());
            let _ = line.to.send(wire::EXIT, &code.to_le_bytes());
            // As below: he hangs up when he has read it all.
            let _ = from.read(&mut [0]);
            line.to.hang_up();
            return Ok(());
        }
        let terminal = self.terminal();
        if let Some(t) = &mut program.tty { t.name.get_or_insert_with(|| format!("/dev/pts/{}", terminal.number).into_bytes()); }
        let ses = Arc::new(program.session(Env::of(env), Some(Arc::new(Remote(line.clone())))));
        let id = self.eng.job_id_for(process);
        let run = program.run;
        let job = self.eng.spawn(id, ses, |s| Ok(Devices::new(s)), move |job| work(job, run)).map_err(|_| io::Error::other("no thread"))?;
        let halt = lock(&self.eng.jobs).get(&id).map(|j| j.halt.clone());
        if let Some(h) = halt { let _ = line.halt.set(h); }
        let listener = line.clone();
        let listens = std::thread::Builder::new().name("guest".into()).stack_size(128 << 10).spawn(move || listener.listen(&mut from));
        // Without that thread nobody would notice the caller's death.
        if listens.is_err() { line.lost() }
        let code = job.join().ok().flatten().unwrap_or(1);
        let _ = line.to.send(wire::EXIT, &code.to_le_bytes());
        // He hangs up when he has read it all. Before that this process must not end, or the rest would be lost.
        if let Ok(l) = listens { let _ = l.join(); }
        line.to.hang_up();
        Ok(())
    }

    /// Stops all jobs, this process's own as well. When it returns, `wait` has let the process go on to its end.
    fn stop(&self) {
        lock(&self.state).stopping = true;
        self.changed.notify_all();
        let _ = std::fs::remove_file(super::secret::path(&self.dir));
        let end = Instant::now() + LAST_WORDS;
        while !lock(&self.state).closing {
            // Again and again: a job may have started another one meanwhile.
            for j in lock(&self.eng.jobs).values() { j.halt.end(Why::Stopped) }
            if Instant::now() > end {
                eprintln!("m: some jobs did not end in time and are cut off");
                std::process::exit(241);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn answer(listener: &TcpListener, host: &Weak<Host>) {
    loop {
        let call = listener.accept();
        let Some(host) = host.upgrade() else { return };
        let Ok((s, _)) = call else { std::thread::sleep(Duration::from_millis(20)); continue };
        // If there is no thread for him, he hears nothing and tries again.
        let _ = std::thread::Builder::new().name("call".into()).stack_size(256 << 10).spawn(move || host.serve(s));
    }
}

// ---- one connection as the devices of its job see it ----

struct Line {
    to: Sender,
    state: Mutex<Heard>,
    news: Condvar,
    halt: OnceLock<Arc<Halt>>,
}

/// What has come from the caller.
#[derive(Default)]
struct Heard {
    input: VecDeque<u8>,
    /// Bytes taken out of `input` that he does not know of yet.
    taken: usize,
    ended: bool,
    gone: bool,
    done: Option<i64>,
    broken: Option<i32>,
}

impl Line {
    fn listen(&self, from: &mut impl Read) {
        while let Ok(Some((kind, b))) = receive(from) { if !self.hear(kind, &b) { break } }
        self.lost();
    }
    /// False: that makes no sense, and the connection is as good as lost.
    fn hear(&self, kind: u8, b: &[u8]) -> bool {
        let mut h = lock(&self.state);
        match kind {
            wire::INPUT if h.input.len() + b.len() <= 2 * WINDOW => h.input.extend(b),
            wire::INPUT_END => h.ended = true,
            wire::DONE => { let Some(n) = wire::number(b) else { return false }; h.done = Some(i64::from_le_bytes(n)) }
            wire::BROKEN => { let Some(n) = wire::number(b) else { return false }; h.broken = Some(i32::from_le_bytes(n)) }
            _ => return false,
        }
        drop(h);
        self.news.notify_all();
        true
    }
    /// The caller is gone, and his job goes as if its process had been killed.
    fn lost(&self) {
        // The job must know before anything looks to it like the end of the input.
        if let Some(h) = self.halt.get() { h.end(Why::Gone) }
        lock(&self.state).gone = true;
        self.news.notify_all();
    }
}

struct Remote(Arc<Line>);

impl Far for Remote {
    fn input(&self) -> Box<dyn Read + Send> { Box::new(Keys(self.0.clone())) }
    fn output(&self) -> Box<dyn Write + Send> { Box::new(Paper { line: self.0.clone(), kind: wire::OUTPUT }) }
    fn errors(&self) -> Box<dyn Write + Send> { Box::new(Paper { line: self.0.clone(), kind: wire::ERRORS }) }
    fn system(&self, command: &[u8], dir: &Path) -> i64 {
        let mut p = Parts::default();
        p.name(dir.as_os_str());
        p.put(command);
        if self.0.to.send(wire::SYSTEM, &p.done()).is_err() { self.0.lost() }
        let mut h = lock(&self.0.state);
        while h.done.is_none() && !h.gone { h = self.0.news.wait(h).unwrap_or_else(PoisonError::into_inner) }
        h.done.take().unwrap_or(127)
    }
}

struct Keys(Arc<Line>);
impl Read for Keys {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        let mut h = lock(&self.0.state);
        while h.input.is_empty() && !h.ended && !h.gone { h = self.0.news.wait(h).unwrap_or_else(PoisonError::into_inner) }
        // What was typed together stays together: Ctrl-C takes back what came with it. The queue lies in up to two parts.
        let mut n = h.input.read(b)?;
        n += h.input.read(&mut b[n..])?;
        h.taken += n;
        let tell = if h.taken >= WINDOW / 4 { std::mem::take(&mut h.taken) } else { 0 };
        drop(h);
        if tell > 0 && self.0.to.send(wire::TAKEN, &(tell as u32).to_le_bytes()).is_err() { self.0.lost() }
        Ok(n)
    }
}

struct Paper { line: Arc<Line>, kind: u8 }
impl Write for Paper {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        // That his standard output is closed is news to the program, as it would be in a process of its own, only later.
        match lock(&self.line.state).broken.take() {
            Some(0) => return Err(ErrorKind::BrokenPipe.into()),
            Some(n) => return Err(io::Error::from_raw_os_error(n)),
            None => {}
        }
        let b = &b[..b.len().min(PIECE)];
        self.line.to.send(self.kind, b).inspect_err(|_| self.line.lost())?;
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}
