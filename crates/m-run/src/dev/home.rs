//! The program a job belongs to: this process, or another one that is connected and only lends its terminal. A job begun with
//! JOB has none; what it starts writes to the job's files.

use super::console;
use super::out::{std_file, Stdin};
use std::fs::File;
use std::io::{self, Read, Write};
use std::mem::ManuallyDrop;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

/// Standard input and output of a program.
pub struct Ends {
    /// None: files or pipes.
    pub tty: Option<Tty>,
    /// Are standard input and output files on disk?
    pub on_disk: [bool; 2],
    /// None: this process.
    pub far: Option<Arc<dyn Far>>,
}

#[derive(Clone)]
pub struct Tty {
    /// Windows has no names for terminals.
    pub name: Option<Vec<u8>>,
    pub rows: i64,
    pub cols: i64,
    /// A terminal of the system, not pipes that are to be taken for one.
    pub real: bool,
}

impl Ends {
    /// Of this process. With `pretend` they count as a terminal of so many rows and columns, whatever they are.
    pub fn own(pretend: Option<(i64, i64)>) -> Ends {
        use std::io::IsTerminal;
        let real = pretend.is_none() && io::stdin().is_terminal() && io::stdout().is_terminal();
        let size = pretend.or_else(|| real.then(|| console::size().unwrap_or((24, 80))));
        let tty = size.map(|(rows, cols)| Tty { name: console::name(), rows, cols, real });
        Ends { tty, on_disk: [0, 1].map(console::on_disk), far: None }
    }
}

/// A connected program. Its streams fail or end when the program does.
pub trait Far: Send + Sync {
    fn input(&self) -> Box<dyn Read + Send>;
    fn output(&self) -> Box<dyn Write + Send>;
    fn errors(&self) -> Box<dyn Write + Send>;
    /// ZSYSTEM: the program runs the command, at its own terminal, and says what `$ZSYSTEM` is to be.
    fn system(&self, line: &[u8], dir: &Path) -> i64;
}

pub enum Home {
    Own,
    Far(Arc<dyn Far>),
    /// The files of a job begun with JOB. None: what is written goes nowhere.
    Job { out: Option<File>, err: Option<File> },
}

/// Standard output that stays open when its writer is done.
struct OwnOut(ManuallyDrop<File>);
impl Write for OwnOut {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.0.write(b) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side { Out, Err }

impl Home {
    pub fn stdin(&self) -> Box<dyn Read + Send> { if let Home::Far(f) = self { f.input() } else { Box::new(Stdin::new()) } }
    pub fn stdout(&self) -> Box<dyn Write + Send> { if let Home::Far(f) = self { f.output() } else { Box::new(OwnOut(ManuallyDrop::new(std_file(1)))) } }

    /// Writes to standard error. Nobody wants to hear that this failed.
    pub fn complain(&mut self, text: &[u8]) {
        let _ = match self {
            Home::Own => io::stderr().write_all(text),
            Home::Far(f) => f.errors().write_all(text),
            Home::Job { err, .. } => err.as_mut().map_or(Ok(()), |f| f.write_all(text)),
        };
    }

    /// Lets a command write where this job's program does. For a connected program a thread carries it there; the receiver
    /// hears when all of it has gone.
    pub fn lend(&self, c: &mut Command, side: Side) -> io::Result<Option<Receiver<()>>> {
        let mut give = |s: Stdio| { if side == Side::Out { c.stdout(s); } else { c.stderr(s); } };
        match self {
            Home::Own => Ok(None),
            Home::Job { out, err } => {
                let f = if side == Side::Out { out } else { err };
                give(match f { Some(f) => f.try_clone()?.into(), None => Stdio::null() });
                Ok(None)
            }
            Home::Far(f) => {
                let (from, to) = io::pipe()?;
                let out = if side == Side::Out { f.output() } else { f.errors() };
                let done = carry(from, out)?;
                give(to.into());
                Ok(Some(done))
            }
        }
    }

    /// Commands of others must not touch this process's console, where Ctrl-C or a READ would meet the wrong user.
    pub fn apart(&self, _c: &mut Command) {
        #[cfg(windows)]
        if !matches!(self, Home::Own) {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            std::os::windows::process::CommandExt::creation_flags(_c, CREATE_NO_WINDOW);
        }
    }
}

fn carry(mut from: io::PipeReader, mut to: Box<dyn Write + Send>) -> io::Result<Receiver<()>> {
    let (tell, done) = channel();
    std::thread::Builder::new().name("carry".into()).stack_size(128 << 10).spawn(move || {
        let _ = io::copy(&mut from, &mut to);
        let _ = tell.send(());
    })?;
    Ok(done)
}
