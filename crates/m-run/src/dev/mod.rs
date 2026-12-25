//! Devices: the terminal, files, processes behind pipes, and TCP sockets.
//!
//! One `Devices` belongs to one job and lives in that job's thread. Arguments arrive evaluated. The interpreter sets $TEST
//! from the `bool` results. All per-device state ($X, $Y, $KEY, $ZB, $ZA, $ZEOF, $DEVICE) belongs to the device and the getters
//! below answer for the current one.
//!
//! Errors: return the MErr. The interpreter then asks `take_exception()`; if the device that failed has an EXCEPTION
//! string, it runs that instead of $ETRAP or $ZTRAP. After READ at the end of a file without EXCEPTION, return IOEOF.
//!
//! What the interpreter should know beyond that:
//! - Ctrl-C during READ: the READ returns CTRLC and `interrupt` is set. Not an error for $ETRAP: enter direct mode, and on
//!   ZCONTINUE run the same READ again.
//! - `halted()` after an error: the program read past the end of its standard input a second time. YottaDB ends the process
//!   then, quietly and with exit code 0, whatever $ETRAP says.
//! - `dir` is the job's current folder. Keep it equal to $ZDIRECTORY.
//! - `direct_line` is the prompt of direct mode, `message` shows its error texts, `system` is ZSYSTEM, `zclose` is $ZCLOSE,
//!   `zsearch` and `zparse` are the functions of that name.

pub mod codes;
pub mod console;
mod edit;
mod file;
mod fs;
mod home;
mod line;
mod out;
mod params;
mod pipe;
mod queue;
mod record;
mod socket;
mod state;
mod term;

use crate::session::{Env, Session};
use file::{FileDev, Input, Null, Output, Std};
pub use home::{Ends, Far, Tty};
use home::Home;
use line::Line;
use m_value::{MErr, Res, Val};
pub use out::std_file;
use out::Stdout;
use params::{resolve, Par};
use queue::{Limit, Queue};
use socket::SocketDev;
use state::{Closed, Dev};
use std::collections::HashSet;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use term::Term;

/// `KEYWORD` or `KEYWORD=value`, keyword in upper case as written (abbreviations are not expanded). A plain expression has no
/// keyword.
#[derive(Clone, Debug)]
pub struct Param {
    pub key: Option<Vec<u8>>,
    pub val: Option<Val>,
}

struct Slot {
    name: Vec<u8>,
    dev: Box<dyn Dev>,
    closed: bool,
    /// A PIPE's STDERR device, which goes when the PIPE goes.
    errors: Option<Vec<u8>>,
}

pub struct Devices {
    /// Set by the device (or a signal handler) when the job must stop at the next line for Ctrl-C. The interpreter clears it.
    pub interrupt: Arc<AtomicBool>,
    /// The job's current folder, for relative file names.
    pub dir: PathBuf,
    env: Env,
    home: Home,
    /// The first is the principal device.
    all: Vec<Slot>,
    cur: usize,
    failed: Option<Vec<u8>>,
    zclose: i64,
    halted: bool,
    old_lines: edit::History,
    searches: fs::Searches,
    pool: socket::Pool,
    /// Standard output, if it is a terminal or is to be taken for one.
    out: Option<Stdout>,
    line: Option<Line>,
    /// This process's console is in raw mode for this job.
    raw: bool,
    /// Files older than this were there before the program started,
    start: SystemTime,
    /// but not these: Linux dates a new file by its last clock tick, some milliseconds early, so this job's first ones can look older.
    early: HashSet<PathBuf>,
}

impl Devices {
    /// Principal device on the program's standard input and output.
    pub fn new(ses: &Session) -> Devices {
        let stop: Arc<AtomicBool> = Arc::default();
        let home = ses.ends.far.clone().map_or(Home::Own, Home::Far);
        let Some(tty) = &ses.ends.tty else { return Devices::on_streams(ses, home, stop) };
        let out = Stdout::new(home.stdout(), true);
        // A connected program looks after its console itself.
        let raw = tty.real && ses.ends.far.is_none();
        if raw { console::raw(true) }
        let line = Line::start(raw, home.stdin(), &out, &stop);
        let t = Term::new(line.clone(), out.clone(), tty.rows, tty.cols);
        // Programs look for "/dev/pts".
        let name = tty.name.clone().unwrap_or_else(|| b"/dev/pts/0".to_vec());
        let mut d = Devices::with(ses, home, name, Box::new(t), stop);
        (d.out, d.line, d.raw) = (Some(out), Some(line), raw);
        d
    }

    fn on_streams(ses: &Session, home: Home, stop: Arc<AtomicBool>) -> Devices {
        let [i, o] = ses.ends.on_disk;
        let std = Std::new(Input::Queue(Queue::new(home.stdin())), i, Output::Stdout(Stdout::new(home.stdout(), false), o));
        Devices::with(ses, home, b"0".to_vec(), Box::new(std), stop)
    }

    fn with(ses: &Session, home: Home, name: Vec<u8>, dev: Box<dyn Dev>, interrupt: Arc<AtomicBool>) -> Devices {
        Devices { interrupt, dir: ses.dir.clone(), env: ses.env.clone(), home, all: vec![Slot { name, dev, closed: false, errors: None }], cur: 0,
            failed: None, zclose: 0, halted: false, old_lines: Default::default(), searches: Default::default(), pool: Default::default(),
            out: None, line: None, raw: false, start: ses.compiled_until, early: HashSet::new() }
    }

    /// YottaDB looks for JOB's INPUT twice: first in the folder of the job that starts the other one, here.
    pub fn check_job_input(&self, input: &[u8]) -> Res<()> {
        if is_null(input) || socket::named(input).is_some() || self.dir.join(fs::to_path(input)).exists() { return Ok(()) }
        Err(bad_file("INPUT", input))
    }
    /// For the JOB command: principal device reads `input` and writes `output`; errors that nobody traps go to `error`.
    /// "/dev/null" (and "NUL") mean nothing at all, on Windows too. The names belong to `dir`, the new job's folder.
    pub fn for_job(ses: &Session, dir: &Path, input: &[u8], output: &[u8], error: &[u8]) -> Res<Devices> {
        // Both ends of one connection, or one end of it and a file.
        let socks = [input, output].map(socket::named);
        // The missing T is YottaDB's.
        let taken = |h: &[u8], what: &str| SocketDev::for_job(h, &ses.env).ok_or_else(|| bad_file(what, &[b"SOCKET:", h].concat()));
        let from_file = !is_null(input) && socks[0].is_none();
        std::fs::read_dir(dir).map_err(|e| job_fail(" - CHDIR error", &e))?;
        if let [Some(a), Some(b)] = socks { if a == b { return Devices::job(ses, Box::new(taken(a, "INPUT")?), dir, None, error) } }
        let i = if from_file { Input::File(File::open(dir.join(fs::to_path(input))).map_err(|e| job_fail(" in opening STDIN", &e))?) } else { Input::Nothing };
        let to_file = !is_null(output) && socks[1].is_none();
        let out = if to_file { Some(create(dir, output).map_err(|e| job_fail(" in creating STDOUT", &e))?) } else { None };
        let o = match &out { Some(f) => Output::File(f.try_clone().map_err(|e| job_fail(" in creating STDOUT", &e))?, vec![]), None => Output::Nothing };
        let mut dev: Box<dyn Dev> = Box::new(Std::new(i, true, o));
        if let Some(h) = socks[0] { dev = Box::new(socket::Pair { input: Box::new(taken(h, "INPUT")?), output: dev }) }
        if let Some(h) = socks[1] { dev = Box::new(socket::Pair { input: dev, output: Box::new(taken(h, "OUTPU")?) }) }
        Devices::job(ses, dev, dir, out, error)
    }
    fn job(ses: &Session, dev: Box<dyn Dev>, dir: &Path, out: Option<File>, error: &[u8]) -> Res<Devices> {
        let err = if is_null(error) { None } else { Some(create(dir, error).map_err(|e| job_fail(" in creating STDERR", &e))?) };
        let mut d = Devices::with(ses, Home::Job { out, err }, b"0".to_vec(), dev, Arc::default());
        d.dir = dir.to_path_buf();
        Ok(d)
    }

    // ---- commands ----

    fn find(&self, name: &[u8]) -> Option<usize> {
        if name.is_empty() || name == b"0" { return Some(0) }
        self.all.iter().position(|s| s.name == name)
    }

    /// Notes the EXCEPTION of the device a command failed on.
    fn seal<T>(&mut self, i: usize, r: Res<T>) -> Res<T> {
        if let Err(e) = &r {
            let x = &self.all[i].dev.st().exception;
            if !x.is_empty() && e.code != codes::CTRLC { self.failed = Some(x.clone()) }
        }
        r
    }

    fn limit(&self, t: Option<Duration>) -> Limit { Limit::new(t, &self.interrupt) }

    /// OPEN. `Ok(false)` only when a timeout was given and it ran out. `mnemonic` is the third argument ("SOCKET", "PIPE", ...).
    pub fn open(&mut self, dev: &[u8], params: &[Param], timeout: Option<Duration>, mnemonic: Option<&[u8]>) -> Res<bool> {
        let ps = resolve(params, params::O)?;
        let r = self.open_it(dev, &ps, timeout, mnemonic.unwrap_or(b""));
        if r.is_err() { self.failed = ps.iter().rev().find(|p| p.key == "EXCEPTION").map(|p| p.bytes()).filter(|x| !x.is_empty()) }
        r
    }

    fn open_it(&mut self, name: &[u8], ps: &[Par], timeout: Option<Duration>, mnemonic: &[u8]) -> Res<bool> {
        let lim = self.limit(timeout);
        if let Some(i) = self.find(name) {
            let ok = self.all[i].dev.reopen(ps, &lim)?;
            self.all[i].closed = false;
            return Ok(ok);
        }
        let mut errors = None;
        let dev: Box<dyn Dev> = match mnemonic.to_ascii_uppercase().as_slice() {
            b"PIPE" => {
                // The process may write where we do: what was written before it comes first.
                self.all[0].dev.flush()?;
                let (d, err) = pipe::PipeDev::open(name, ps, &self.env, &self.dir, &self.home)?;
                if let Some((n, e)) = err { self.add(&n, Box::new(e), None); errors = Some(n) }
                Box::new(d)
            }
            b"SOCKET" => match SocketDev::open(ps, &self.env, &lim)? {
                Some(d) => Box::new(d),
                None => return Ok(false),
            },
            b"" if is_null(name) => { let mut d = Null::new(); d.use_dev(ps)?; Box::new(d) }
            b"" if name == b"/dev/tty" => match self.all[0].dev.as_term() {
                Some(t) => { let mut t = t.twin(); t.use_dev(ps)?; Box::new(t) }
                None => return Err(codes::open_fail(name, &std::io::ErrorKind::NotFound.into())),
            },
            b"" => {
                let p = self.dir.join(fs::to_path(name));
                let new = ps.iter().any(|p| matches!(p.key, "NEWVERSION" | "TRUNCATE")) || !p.exists();
                let d = FileDev::open(name, &p, ps)?;
                if new && older(&p, self.start) { self.early.insert(fs::full(&self.dir, name)); }
                Box::new(d)
            }
            _ => return Err(MErr::with(codes::INVMNEMCSPC, mnemonic)),
        };
        self.add(name, dev, errors);
        Ok(true)
    }

    fn add(&mut self, name: &[u8], dev: Box<dyn Dev>, errors: Option<Vec<u8>>) {
        if self.find(name).is_none() { self.all.push(Slot { name: name.to_vec(), dev, closed: false, errors }) }
    }

    /// USE. An empty name is not special: YottaDB decides what "" or 0 means, so do as it does.
    pub fn use_dev(&mut self, dev: &[u8], params: &[Param], _mnemonic: Option<&[u8]>) -> Res<()> {
        let ps = resolve(params, params::U)?;
        let i = self.find(dev).filter(|i| !self.all[*i].closed).ok_or(MErr::new(codes::IONOTOPEN))?;
        if i != self.cur {
            let r = self.all[self.cur].dev.flush();
            self.seal(self.cur, r)?;
            self.cur = i;
        }
        if ps.is_empty() { return Ok(()) }
        let r = self.all[i].dev.use_dev(&ps);
        if let Some(s) = self.all[i].dev.as_socket() { for h in s.detached.drain(..) { self.pool.add(h) } }
        self.seal(i, r)
    }

    pub fn close(&mut self, dev: &[u8], params: &[Param]) -> Res<()> {
        let mut ps = resolve(params, params::C)?;
        let Some(i) = self.find(dev).filter(|i| !self.all[*i].closed) else { return Ok(()) };
        for p in &mut ps {
            if matches!(p.key, "RENAME" | "REPLACE") { p.val = Val::str(&fs::from_path(&self.dir.join(fs::to_path(&p.bytes())))) }
        }
        if i == 0 { let r = self.all[0].dev.flush(); return self.seal(0, r) }
        let r = self.all[i].dev.close(&ps);
        let how = self.seal(i, r);
        if let Some(n) = self.all[i].dev.status() { self.zclose = n }
        match how {
            Ok(Closed::Open) => {}
            Ok(Closed::Kept) => self.all[i].closed = true,
            // The device is gone even if something went wrong.
            _ => {
                let errors = self.remove(i);
                if let Some(j) = errors.and_then(|n| self.find(&n)) { self.remove(j); }
                return how.map(|_| ());
            }
        }
        if self.cur == i { self.cur = 0 }
        how.map(|_| ())
    }

    /// Forgets a device that is closed. If it was the current one, that is now the principal device.
    fn remove(&mut self, i: usize) -> Option<Vec<u8>> {
        if self.cur > i { self.cur -= 1 } else if self.cur == i { self.cur = 0 }
        self.all.remove(i).errors
    }

    /// WRITE expr, and the prompt string of READ. Moves $X and $Y.
    pub fn write(&mut self, s: &[u8]) -> Res<()> { let r = self.all[self.cur].dev.write(s); self.seal(self.cur, r) }
    /// WRITE !
    pub fn newline(&mut self) -> Res<()> { let r = self.all[self.cur].dev.newline(); self.seal(self.cur, r) }
    /// WRITE #
    pub fn page(&mut self) -> Res<()> { let r = self.all[self.cur].dev.page(); self.seal(self.cur, r) }
    /// WRITE ?n
    pub fn tab(&mut self, col: i64) -> Res<()> {
        if col <= self.x() { return Ok(()) }
        let r = self.all[self.cur].dev.tab(col);
        self.seal(self.cur, r)
    }
    /// WRITE *n
    pub fn write_char(&mut self, code: i64) -> Res<()> { self.write(&[code as u8]) }
    /// WRITE /name(args)
    pub fn control(&mut self, name: &[u8], args: &[Val]) -> Res<()> { self.control_test(name, args).map(|_| ()) }
    /// WRITE /name(args). The bool, if any, goes to $TEST: `/WAIT(5)` on a socket.
    pub fn control_test(&mut self, name: &[u8], args: &[Val]) -> Res<Option<bool>> {
        let lim = self.limit(None);
        let r = self.all[self.cur].dev.control(name, args, &lim);
        self.seal(self.cur, r)
    }

    /// READ v, READ v#count. `Duration::ZERO` is `:0`. Returns what was read and whether it ended before the timeout.
    pub fn read(&mut self, count: Option<i64>, timeout: Option<Duration>) -> Res<(Vec<u8>, bool)> {
        if count.is_some_and(|n| n <= 0) { return self.seal(self.cur, Err(MErr::new(codes::RDFLTOOSHORT))) }
        if count.is_some_and(|n| n > m_value::MAX_STRING as i64) { return self.seal(self.cur, Err(MErr::new(codes::RDFLTOOLONG))) }
        let lim = self.limit(timeout);
        let r = self.all[self.cur].dev.read(count, &lim);
        self.input_ended(r.is_err());
        self.seal(self.cur, r)
    }
    /// READ *v: the character's code, or -1 with `false` when the time ran out.
    pub fn read_char(&mut self, timeout: Option<Duration>) -> Res<(i64, bool)> {
        let lim = self.limit(timeout);
        let r = self.all[self.cur].dev.read_char(&lim);
        self.input_ended(r.is_err());
        self.seal(self.cur, r)
    }
    fn input_ended(&mut self, failed: bool) {
        if failed && self.cur == 0 {
            let d = &mut self.all[0].dev;
            self.halted = d.as_std().map(|s| s.done()).unwrap_or(false) || d.as_term().is_some_and(|t| t.st.zeof);
        }
    }
    /// After an Err of READ: standard input has ended and the job must end too.
    pub fn halted(&self) -> bool { self.halted }

    // ---- special variables, for the current device ----

    fn st(&self) -> &state::State { self.all[self.cur].dev.st() }
    fn st_in(&self) -> &state::State { self.all[self.cur].dev.st_in() }
    /// One line of ZWRITE or ZSHOW, in pieces if the device is narrower.
    pub fn line(&mut self, l: &[u8]) -> Res<()> {
        let n = match self.all[self.cur].dev.cut() { 0 => l.len().max(1), n => n as usize };
        for l in l.chunks(n) { self.write(l)?; self.newline()? }
        if l.is_empty() { self.newline()? }
        Ok(())
    }
    pub fn x(&self) -> i64 { self.st().x }
    pub fn y(&self) -> i64 { self.st().y }
    pub fn set_x(&mut self, v: i64) { self.all[self.cur].dev.st_mut().x = v.max(0) }
    pub fn set_y(&mut self, v: i64) { self.all[self.cur].dev.st_mut().y = v.max(0) }
    /// $IO: the name of the current device.
    pub fn io(&self) -> Vec<u8> { self.all[self.cur].name.clone() }
    /// $PRINCIPAL
    pub fn principal(&self) -> Vec<u8> { self.all[0].name.clone() }
    pub fn key(&self) -> Vec<u8> { self.st_in().key.clone() }
    pub fn set_key(&mut self, v: &[u8]) { self.all[self.cur].dev.st_mut().key = v.to_vec() }
    pub fn zb(&self) -> Vec<u8> { self.st_in().zb.clone() }
    pub fn za(&self) -> i64 { self.st_in().za }
    pub fn zeof(&self) -> bool { self.st_in().zeof }
    /// $DEVICE, for example "0" or "1,...".
    pub fn device(&self) -> Vec<u8> { self.st_in().device.clone() }
    /// $ZPIN and $ZPOUT when they differ from $PRINCIPAL; None means "same as $PRINCIPAL".
    pub fn zpin(&self) -> Option<Vec<u8>> { (self.all[0].name == b"0").then(|| b"0< /".to_vec()) }
    pub fn zpout(&self) -> Option<Vec<u8>> { (self.all[0].name == b"0").then(|| b"0> /".to_vec()) }
    /// $ZSOCKET(device,keyword[,index[,part]]): `part` chooses one of the delimiters.
    pub fn zsocket(&self, dev: &[u8], what: &[u8], index: Option<i64>, part: Option<i64>) -> Res<Vec<u8>> {
        let i = if dev.is_empty() { self.cur } else { self.find(dev).filter(|i| !self.all[*i].closed).ok_or(MErr::new(codes::IONOTOPEN))? };
        self.all[i].dev.socket(what, index, part)
    }
    /// $ZCLOSE: how the process of the last closed PIPE ended.
    pub fn zclose(&self) -> i64 { self.zclose }

    pub fn zsearch(&mut self, pattern: &[u8], stream: i64) -> Res<Vec<u8>> { self.searches.next(&self.env, &self.dir, pattern, stream) }
    /// Arguments of $ZPARSE; missing ones are empty.
    pub fn zparse(&self, args: [&[u8]; 5]) -> Res<Vec<u8>> { fs::zparse(&self.env, &self.dir, args) }

    /// Was the file there before the program started?
    pub fn was_there(&self, p: &Path) -> bool { older(p, self.start) && !self.early.contains(&fs::full(&self.dir, &fs::from_path(p))) }
    /// A path as messages show it.
    pub fn full(&self, p: &Path) -> Vec<u8> { fs::from_path(&fs::full(&self.dir, &fs::from_path(p))) }

    // ---- direct mode ----

    /// Shows the prompt on the principal device and reads a line, with editing on a terminal. None: the input has ended.
    /// Err is Ctrl-C (nothing more to do than to show it and prompt again) or a trapped character.
    pub fn direct_line(&mut self, prompt: &[u8]) -> Res<Option<Vec<u8>>> {
        let cur = std::mem::replace(&mut self.cur, 0);
        let r = self.all[cur].dev.flush().and_then(|_| self.prompt(prompt));
        self.cur = cur;
        r
    }

    fn prompt(&mut self, prompt: &[u8]) -> Res<Option<Vec<u8>>> {
        let lim = self.limit(None);
        let d = &mut self.all[0].dev;
        if d.as_term().is_none() {
            if d.st_in().zeof { return Ok(None) }
            d.newline()?;
            d.write(prompt)?;
            d.newline()?;
            let (l, _) = d.read(None, &lim)?;
            return Ok((!l.is_empty() || !d.st_in().zeof).then_some(l));
        }
        let Some(t) = d.as_term() else { return Ok(None) };
        t.out.put(&[b"\n\r", prompt, b"\x1b[?1h\x1b="].concat())?;
        (t.st.x, t.st.za) = (0, 0);
        t.st.down(1);
        let old = &mut self.old_lines;
        t.with_keys(|t| {
            let mut e = edit::Edit::new(t, Some(edit::Direct { prompt, old }));
            let line = loop {
                let (l, _) = e.run(m_value::MAX_STRING, &lim)?;
                if !e.recall()? { break l }
            };
            t.st.down(1);
            if std::mem::take(&mut t.st.zeof) && line.is_empty() { t.out.put(b"\n")?; return Ok(None) }
            t.out.put(b"\x1b[?1l\x1b>\n")?;
            Ok(Some(line))
        }).inspect(|l| if let Some(l) = l { self.old_lines.add(l) })
    }

    /// Shows an error or a notice as direct mode does: on the terminal, or on standard error if the output goes elsewhere.
    /// Lines are separated by LF.
    pub fn message(&mut self, text: &[u8]) -> Res<()> {
        self.all[self.cur].dev.flush()?;
        let text = &[text, b"\n"].concat()[..];
        if let Home::Job { .. } = self.home { self.home.complain(text); return Ok(()) }
        let d = &mut self.all[0].dev;
        if d.as_term().is_none() {
            if d.st().x > 0 { d.newline()? }
            d.flush()?;
            self.home.complain(text);
            // They count as lines of the principal device, although they do not go through it.
            d.st_mut().down(text.iter().filter(|c| **c == b'\n').count() as i64);
            return Ok(());
        }
        if d.st().x > 0 { d.newline()? }
        for l in text[..text.len() - 1].split(|c| *c == b'\n') { d.write(l)?; d.newline()? }
        Ok(())
    }

    // ---- other hooks ----

    /// After an Err from this module: the EXCEPTION string of the device that failed, if it has one.
    pub fn take_exception(&mut self) -> Option<Vec<u8>> { self.failed.take() }
    /// Lines of ZSHOW "D".
    pub fn show(&self) -> Vec<Vec<u8>> {
        let mut l: Vec<(Vec<u8>, Vec<Vec<u8>>)> = self.all.iter().map(|s| (s.name.clone(), s.dev.show())).collect();
        l.extend(self.pool.show().map(|p| (b"YGTMSOCKETPOOL".to_vec(), p)));
        l.sort();
        l.into_iter().flat_map(|(name, mut lines)| {
            if let Some(f) = lines.first_mut() { *f = [&name[..], b" ", f].concat() }
            lines
        }).collect()
    }
    /// Pushes buffered output out. The interpreter calls it before HANG, ZSYSTEM, JOB and at the end of the job.
    pub fn flush(&mut self) -> Res<()> {
        for i in 0..self.all.len() { let r = self.all[i].dev.flush(); self.seal(i, r)? }
        Ok(())
    }
    /// The value of an environment variable.
    pub fn env(&self, name: &str) -> Option<std::ffi::OsString> { self.env.get(name) }

    /// ZSYSTEM: runs a command in the shell. The result is for $ZSYSTEM.
    pub fn system(&mut self, line: &[u8]) -> Res<i64> {
        self.flush()?;
        if let Home::Far(f) = &self.home { return Ok(f.system(line, &self.dir)) }
        // The command gets the console as it was before us.
        let console = self.line.as_ref().filter(|_| self.raw);
        if let Some(l) = console { l.away(true); console::raw(false) }
        let through = self.out.as_ref().filter(|_| !self.raw);
        let n = pipe::system(line, &self.env, &self.dir, &self.home, through);
        if let Some(l) = console { l.away(false); console::raw(true) }
        Ok(n)
    }
    /// The job ends: close everything.
    pub fn close_all(&mut self) {
        let _ = self.flush();
        for s in self.all[1..].iter_mut().filter(|s| !s.closed) { let _ = s.dev.close(&[]); }
        self.all.truncate(1);
        self.cur = 0;
        let _ = self.all[0].dev.close(&[]);
        if std::mem::take(&mut self.raw) { console::raw(false) }
    }
}

/// ZSYSTEM of a connected program, which runs the command itself. `pretend`: its standard output only acts as a terminal.
pub fn run_command(line: &[u8], dir: &Path, pretend: bool) -> i64 {
    let through = pretend.then(|| Stdout::new(Home::Own.stdout(), true));
    pipe::system(line, &Env::default(), dir, &Home::Own, through.as_ref())
}

fn older(p: &Path, than: SystemTime) -> bool { std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t < than) }
/// What was in the file before is gone, as with YottaDB.
fn create(dir: &Path, name: &[u8]) -> std::io::Result<File> { File::create(dir.join(fs::to_path(name))) }
fn bad_file(what: &str, name: &[u8]) -> MErr { MErr { code: m_value::err::codes::PARFILSPC, args: vec![what.into(), name.to_vec()] } }
/// JOBFAIL with the messages that YottaDB chains to it.
fn job_fail(what: &str, e: &std::io::Error) -> MErr {
    let c = codes::errno(e);
    MErr { code: codes::JOBFAIL, args: vec![what.into(), c.name.into(), c.text.into()] }
}

fn is_null(name: &[u8]) -> bool { name == b"/dev/null" || name.eq_ignore_ascii_case(b"nul") }
