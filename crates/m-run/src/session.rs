//! What belongs to one program and not to the engine: its environment, folder, arguments and terminal. Programs that share a
//! database are jobs of the one that has it open, each with a session of its own; jobs begun with JOB use that of their parent.

use crate::dev::Ends;
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// Environment variables: those of this process, or the copy that a connected program sent.
#[derive(Clone, Default)]
pub struct Env(Option<Arc<[(OsString, OsString)]>>);

impl Env {
    pub fn of(all: Vec<(OsString, OsString)>) -> Env { Env(Some(all.into())) }
    pub fn get(&self, name: &str) -> Option<OsString> {
        let Some(all) = &self.0 else { return std::env::var_os(name) };
        // Windows does not tell Path from PATH.
        let same = |n: &OsStr| if cfg!(windows) { n.eq_ignore_ascii_case(name) } else { n == name };
        all.iter().find(|(n, _)| same(n)).map(|(_, v)| v.clone())
    }
    /// What the program starts gets the same variables.
    pub fn give(&self, c: &mut Command) {
        if let Some(all) = &self.0 { c.env_clear().envs(all.iter().map(|(n, v)| (n, v))); }
    }
}

pub struct Session {
    pub env: Env,
    /// The current folder at the start.
    pub dir: PathBuf,
    /// Folders with routines at the start of a job.
    pub dirs: Vec<PathBuf>,
    /// $STACK(0): how the program was started.
    pub how: Vec<u8>,
    pub cmdline: Vec<u8>,
    pub prompt: Vec<u8>,
    /// $ETRAP at the start of a job. If it is empty, $ZTRAP is "B".
    pub etrap: Vec<u8>,
    /// Files older than this count as compiled already: nothing is said about what is wrong with them.
    pub compiled_until: SystemTime,
    /// The source files that have been compiled, each with a hash of its contents.
    compiled: Mutex<HashMap<PathBuf, u64>>,
    pub ends: Ends,
}

impl Session {
    pub fn new(env: Env, dir: PathBuf, dirs: Vec<PathBuf>, ends: Ends) -> Session {
        Session { env, dir, dirs, ends, how: b"-direct".to_vec(), cmdline: vec![], prompt: b"YDB>".to_vec(), etrap: vec![],
            compiled_until: SystemTime::now(), compiled: Mutex::default() }
    }
    /// This process itself.
    pub fn own(dirs: Vec<PathBuf>, ends: Ends) -> Session { Session::new(Env::default(), std::env::current_dir().unwrap_or_default(), dirs, ends) }

    /// Is this the program's first job to compile the file as it is now?
    pub fn first_time(&self, p: &Path, src: &[u8]) -> bool {
        if std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t < self.compiled_until) { return false }
        let mut h = std::hash::DefaultHasher::new();
        std::hash::Hasher::write(&mut h, src);
        let h = std::hash::Hasher::finish(&h);
        crate::engine::lock(&self.compiled).insert(p.to_path_buf(), h) != Some(h)
    }
}
