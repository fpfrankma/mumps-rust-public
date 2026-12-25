//! PIPE devices and the shell for ZSYSTEM.

use super::codes;
use super::home::{Home, Side};
use super::out::Stdout;
use super::params::Par;
use super::queue::{Got, Limit, Queue};
use super::record::{Last, Raw, Rec};
use super::state::{Closed, Dev, State};
use crate::session::Env;
use m_value::{MErr, Res, Val};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

pub struct Ends { to: Option<ChildStdin>, wbuf: Vec<u8>, from: Option<Queue> }

impl Raw for Ends {
    fn put(&mut self, b: &[u8]) -> Res<()> {
        self.wbuf.extend_from_slice(b);
        if self.wbuf.len() > 4096 { self.flush() } else { Ok(()) }
    }
    fn more(&mut self, buf: &mut Vec<u8>, lim: &Limit) -> Res<Got> { Ok(self.from.as_ref().map_or(Got::Eof, |q| q.take(buf, lim))) }
    fn flush(&mut self) -> Res<()> {
        if self.wbuf.is_empty() { return Ok(()) }
        let b = std::mem::take(&mut self.wbuf);
        // Windows has several names for a reader that has gone.
        match &mut self.to { Some(t) => t.write_all(&b).map_err(|_| MErr::new(codes::EPIPE)), None => Err(MErr::new(codes::EBADF)) }
    }
    fn line_done(&mut self) -> Res<()> { self.flush() }
}

pub struct PipeDev {
    rec: Rec<Ends>,
    child: Option<Child>,
    command: Vec<u8>,
    independent: bool,
    status: Option<i64>,
    /// What the process writes where we write is still on its way until these have heard something.
    copies: Vec<Receiver<()>>,
}

fn why(dev: &[u8], text: &[u8]) -> MErr { codes::open_why(dev, "%YDB-I-TEXT", text) }

/// The shell and its option for a command line. Windows gets the POSIX shell that comes with Git if there is one.
fn shell(env: &Env, dir: &Path, named: Option<&[u8]>) -> Option<(PathBuf, &'static str)> {
    let file = |n: &[u8]| Some(dir.join(super::fs::to_path(n))).filter(|p| p.is_file()).map(|p| (p, "-c"));
    if cfg!(windows) {
        if let Some(p) = named.and_then(file) { return Some(p) }
        let unix_name = named.is_none_or(|n| [&b"/bin/sh"[..], b"/bin/bash", b"/usr/bin/bash", b"sh", b"bash"].contains(&n));
        if !unix_name { return None }
        let sh = on_path(env, "sh").or_else(|| Some(PathBuf::from("C:/Program Files/Git/bin/sh.exe")).filter(|p| p.is_file()));
        return Some(sh.map_or((PathBuf::from("cmd.exe"), "/C"), |p| (p, "-c")));
    }
    match named {
        Some(n) => file(n),
        None => Some((env.get("SHELL").map(PathBuf::from).filter(|p| p.is_file()).unwrap_or_else(|| PathBuf::from("/bin/sh")), "-c")),
    }
}

fn on_path(env: &Env, name: &str) -> Option<PathBuf> {
    let ends: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat"] } else { &[""] };
    let all = env.get("PATH")?;
    std::env::split_paths(&all).flat_map(|d| ends.iter().map(move |e| d.join(format!("{name}{e}")))).find(|p| p.is_file())
}

/// A shell that runs `line`, or a bare one if that is empty.
fn command(shell: &(PathBuf, &str), line: &[u8], env: &Env, dir: &Path) -> Command {
    let mut c = Command::new(&shell.0);
    if !line.is_empty() { c.arg(shell.1).arg(super::fs::command_text(line)); }
    env.give(&mut c);
    c.current_dir(dir);
    c
}

/// PARSE: the first word of every command in the line must be something that can run. Gives back the first that is not.
fn unknown_command(line: &[u8], env: &Env, dir: &Path) -> Option<String> {
    const BUILTIN: &str = " cd echo exit export read set test true false trap ulimit umask unset wait eval exec printf kill . : [ ";
    let line = String::from_utf8_lossy(line).into_owned();
    line.split(['|', ';', '&']).filter_map(|part| {
        let w = part.split_whitespace().find(|w| !w.contains('='))?.trim_start_matches(['(', '{']).to_string();
        let known = w.is_empty() || BUILTIN.contains(&format!(" {w} ")) || dir.join(&w).is_file() || on_path(env, &w).is_some();
        (!known).then_some(w)
    }).next()
}

pub fn exit_code(s: ExitStatus) -> i64 {
    #[cfg(unix)]
    { use std::os::unix::process::ExitStatusExt; if let Some(n) = s.signal() { return -(n as i64) } }
    let n = s.code().unwrap_or(-1) as i64;
    // Cygwin's and Git's programs that a signal ended give its number times 256.
    if cfg!(windows) && n > 255 && n < 65536 && n & 255 == 0 { -(n >> 8) } else { n }
}

fn queue(r: impl Read + Send + 'static) -> Queue { Queue::new(r) }

impl PipeDev {
    /// Also gives the name and device for STDERR=.
    pub fn open(name: &[u8], ps: &[Par], env: &Env, dir: &Path, home: &Home) -> Res<(PipeDev, Option<(Vec<u8>, ErrDev)>)> {
        let find = |k: &str| ps.iter().rev().find(|p| p.key == k);
        let line = find("COMMAND").ok_or_else(|| why(name, b"Missing command string"))?.bytes();
        if line.is_empty() { return Err(why(name, b"Command string has no value")) }
        let sh_name = find("SHELL").map(|p| p.bytes());
        let sh = shell(env, dir, sh_name.as_deref()).ok_or_else(|| why(name, &[b"Invalid shell: ", &sh_name.clone().unwrap_or_default()[..]].concat()))?;
        if find("PARSE").is_some() {
            if let Some(w) = unknown_command(&line, env, dir) { return Err(why(name, format!("Invalid command string: {w}").as_bytes())) }
        }
        let (readonly, writeonly) = (find("READONLY").is_some(), find("WRITEONLY").is_some());
        let mut c = command(&sh, &line, env, dir);
        home.apart(&mut c);
        let fail = |e: std::io::Error| codes::open_fail(name, &e);
        let (from, to) = std::io::pipe().map_err(fail)?;
        c.stdin(Stdio::piped());
        let mut copies = vec![];
        let err = match find("STDERR") {
            Some(p) => { let (r, w) = std::io::pipe().map_err(fail)?; c.stderr(w); Some((p.bytes(), r)) }
            None if writeonly => { copies.extend(home.lend(&mut c, Side::Err).map_err(fail)?); None }
            None => { c.stderr(to.try_clone().map_err(fail)?); None }
        };
        if writeonly {
            drop(to);
            copies.extend(home.lend(&mut c, Side::Out).map_err(fail)?);
        } else {
            c.stdout(to);
        }
        let mut child = c.spawn().map_err(fail)?;
        drop(c); // closes our copies of the child's ends
        let ends = Ends { to: child.stdin.take(), wbuf: vec![], from: Some(queue(from)) };
        let mut d = PipeDev { rec: Rec::new(ends), command: line, independent: find("INDEPENDENT").is_some(), status: None, child: None, copies };
        d.rec.st.key = child.id().to_string().into_bytes();
        d.child = Some(child);
        (d.rec.readonly, d.rec.writeonly) = (readonly, writeonly);
        for p in ps { d.rec.set(p)?; }
        let err = err.map(|(n, r)| (n, ErrDev::new(queue(r), writeonly)));
        Ok((d, err))
    }

    /// Waits for the process, but not for ever; -99 says it still runs.
    fn wait(&mut self, limit: Duration) -> i64 {
        let Some(mut c) = self.child.take() else { return 0 };
        let end = Instant::now() + limit;
        loop {
            match c.try_wait() {
                Ok(Some(s)) => { self.arrived(); return exit_code(s) }
                Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(5)),
                _ => return -99,
            }
        }
    }
    /// What the process wrote where we write is to come before what we write next. Something that it left running in the
    /// background may keep the pipe open; that is not waited for.
    fn arrived(&mut self) {
        for c in self.copies.drain(..) { let _ = c.recv_timeout(Duration::from_millis(200)); }
    }
}

impl Dev for PipeDev {
    fn st(&self) -> &State { &self.rec.st }
    fn cut(&self) -> i64 { self.rec.cut() }
    fn st_mut(&mut self) -> &mut State { &mut self.rec.st }
    fn use_dev(&mut self, ps: &[Par]) -> Res<()> {
        for p in ps { self.rec.set(p)?; }
        Ok(())
    }
    fn write(&mut self, b: &[u8]) -> Res<()> { self.rec.write(b) }
    fn newline(&mut self) -> Res<()> { self.rec.newline() }
    fn page(&mut self) -> Res<()> { self.rec.page() }
    fn control(&mut self, name: &[u8], _: &[Val], _: &Limit) -> Res<Option<bool>> {
        if name.eq_ignore_ascii_case(b"EOF") {
            self.rec.finish()?;
            self.rec.last = Last::Nothing;
            self.rec.raw.to = None;
            self.rec.st.device = b"0".to_vec();
        }
        Ok(None)
    }
    fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> { self.rec.read(count, lim) }
    fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)> { self.rec.read_char(lim) }
    fn flush(&mut self) -> Res<()> { self.rec.raw.flush() }

    fn close(&mut self, ps: &[Par]) -> Res<Closed> {
        let mut limit = Duration::from_secs(2);
        if let Some(p) = ps.iter().find(|p| p.key == "TIMEOUT") {
            let n: f64 = String::from_utf8_lossy(&p.val.num()?.to_bytes()).parse().unwrap_or(0.0);
            if n <= 0.0 { return Err(MErr::new(codes::DEVPARMTOOSMALL)) }
            limit = Duration::try_from_secs_f64(n).unwrap_or(Duration::from_secs(1 << 30));
        }
        let _ = self.rec.finish(); // the process may be gone already, that is no error here
        self.rec.raw.to = None;
        self.rec.raw.from = None;
        self.status = Some(if self.independent { 0 } else { self.wait(limit) });
        Ok(Closed::Gone)
    }
    fn status(&self) -> Option<i64> { self.status }

    fn show(&self) -> Vec<Vec<u8>> {
        let ind: &[u8] = if self.independent { b"INDEPENDENT " } else { b"" };
        vec![[&b"OPEN PIPE COMMAND=\""[..], &self.command[..], b"\" ", ind, self.rec.shape(self.rec.sized).as_bytes(), &self.rec.exce()].concat()]
    }
}

/// The device STDERR= makes.
pub struct ErrDev { rec: Rec<Ends> }

impl ErrDev {
    /// WRITEONLY on the PIPE counts for this one as well, which makes it useless; YottaDB does the same.
    fn new(q: Queue, writeonly: bool) -> ErrDev {
        let mut rec = Rec::new(Ends { to: None, wbuf: vec![], from: Some(q) });
        (rec.readonly, rec.writeonly) = (true, writeonly);
        ErrDev { rec }
    }
}

impl Dev for ErrDev {
    fn st(&self) -> &State { &self.rec.st }
    fn cut(&self) -> i64 { self.rec.cut() }
    fn st_mut(&mut self) -> &mut State { &mut self.rec.st }
    fn use_dev(&mut self, ps: &[Par]) -> Res<()> {
        for p in ps { self.rec.set(p)?; }
        Ok(())
    }
    fn write(&mut self, b: &[u8]) -> Res<()> { self.rec.write(b) }
    fn newline(&mut self) -> Res<()> { self.rec.newline() }
    fn page(&mut self) -> Res<()> { self.rec.page() }
    fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> { self.rec.read(count, lim) }
    fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)> { self.rec.read_char(lim) }
    fn flush(&mut self) -> Res<()> { Ok(()) }
    fn close(&mut self, _: &[Par]) -> Res<Closed> { Ok(Closed::Gone) }
    fn show(&self) -> Vec<Vec<u8>> { vec![[b"OPEN PIPE ", self.rec.shape(self.rec.sized).as_bytes(), &self.rec.exce()].concat()] }
}

/// Runs ZSYSTEM's command and waits for it. With `through`, its output goes through our own standard output, which adds the
/// carriage returns a terminal would; else it writes where the job's program writes. Gives what $ZSYSTEM shows: exit code, or
/// the signal's number.
pub fn system(line: &[u8], env: &Env, dir: &Path, home: &Home, through: Option<&Stdout>) -> i64 {
    try_system(line, env, dir, home, through).unwrap_or(127)
}
fn try_system(line: &[u8], env: &Env, dir: &Path, home: &Home, through: Option<&Stdout>) -> Option<i64> {
    let mut c = command(&shell(env, dir, None)?, line, env, dir);
    home.apart(&mut c);
    if let Home::Job { .. } = home { c.stdin(Stdio::null()); }
    let Some(out) = through else {
        for side in [Side::Out, Side::Err] { home.lend(&mut c, side).ok()?; }
        return c.status().ok().map(|s| exit_code(s).abs());
    };
    let (mut r, w) = std::io::pipe().ok()?;
    c.stdin(Stdio::null()).stderr(w.try_clone().ok()?).stdout(w);
    let mut child = c.spawn().ok()?;
    drop(c); // closes our copies of the child's ends
    let mut b = [0u8; 8192];
    while let Ok(n) = r.read(&mut b) {
        if n == 0 { break }
        let _ = out.put(&b[..n]);
        let _ = out.flush();
    }
    child.wait().ok().map(|s| exit_code(s).abs())
}
