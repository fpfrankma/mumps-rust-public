//! What to run and how, as the command line, the environment and the terminal of one `m` say. Either this process runs it, or
//! it goes over a connection to the program that has the database open.

use m_run::dev::{Ends, Far, Tty};
use m_run::{Env, Job, Session};
use m_store::Store;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Default)]
pub struct Program {
    /// `-run`; None is direct mode.
    pub run: Option<Vec<u8>>,
    /// `--sql`: a query to answer instead of running anything.
    pub sql: Option<String>,
    pub cmdline: Vec<u8>,
    pub prompt: Vec<u8>,
    /// Folders with routines.
    pub dirs: Vec<PathBuf>,
    /// The current folder.
    pub dir: PathBuf,
    /// Compiler's messages for every file.
    pub messages: bool,
    pub tty: Option<Tty>,
    pub on_disk: [bool; 2],
}

impl Program {
    pub fn session(&self, env: Env, far: Option<Arc<dyn Far>>) -> Session {
        let ends = Ends { tty: self.tty.clone(), on_disk: self.on_disk, far };
        let mut s = Session::new(env, self.dir.clone(), self.dirs.clone(), ends);
        s.prompt = self.prompt.clone();
        s.cmdline = self.cmdline.clone();
        // YottaDB says what is wrong with a routine when it compiles it, and keeps the result in an object file. We have none, so
        // files from before the start count as compiled, unless the user wants to hear about them.
        if self.messages { s.compiled_until = std::time::SystemTime::UNIX_EPOCH }
        if let Some(e) = &self.run {
            s.how = [b"-run ", &e[..]].concat();
            if !s.cmdline.is_empty() { s.how.extend([b" ", &s.cmdline[..]].concat()) }
        }
        s
    }
}

/// The program's own job; gives its exit code.
pub fn work(job: &mut Job, run: Option<Vec<u8>>) -> i32 {
    match run {
        Some(entry) => job.run(&entry),
        None => { let r = job.direct(); job.finish(r) }
    }
}

/// Answers `--sql`; gives the exit code. A query is one read-only transaction and needs no job of the interpreter, only a
/// number for the store to know it by.
pub fn answer(store: &dyn Store, id: u32, sql: &str, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let a = m_sql::query(store, id, sql);
    store.end_job(id);
    match a {
        Ok(a) => out.write_all(&m_sql::tabs(&a)).and_then(|_| out.flush()).is_err() as i32,
        Err(e) => { let _ = writeln!(err, "m: {e}"); 1 }
    }
}
