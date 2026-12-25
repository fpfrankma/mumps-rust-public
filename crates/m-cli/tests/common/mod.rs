//! What the tests of the program have in common: folders, processes with a limit, a server.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

pub const EXE: &str = env!("CARGO_BIN_EXE_m");

/// A folder of its own for each run, gone when the test is done with it.
pub struct Folder(pub PathBuf);
impl Folder {
    pub fn new() -> Folder {
        static N: AtomicU32 = AtomicU32::new(0);
        let top = std::fs::canonicalize(std::env::temp_dir()).unwrap();
        let d = top.join(format!("m-cli-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&d).unwrap();
        // What canonicalize puts in front of names on Windows does not belong into M programs.
        Folder(PathBuf::from(d.to_string_lossy().trim_start_matches(r"\\?\")))
    }
}
impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

/// Waits for the end of a process and gives its exit code; a hanging one is stopped.
pub fn finish(c: &mut Child, limit: Duration) -> i32 {
    let end = Instant::now() + limit;
    loop {
        if let Some(s) = c.try_wait().unwrap() { return s.code().unwrap_or(-1) }
        if Instant::now() > end { let _ = c.kill(); let _ = c.wait(); return -99 }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// True as soon as `f` is, false if it is not within half a minute: these tests may run while others have the computer.
pub fn soon(mut f: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(30);
    while Instant::now() < end { if f() { return true } std::thread::sleep(Duration::from_millis(5)) }
    f()
}

/// `m --server` on a database; at the end of the test it is told to stop.
pub struct Server { pub db: PathBuf, pub process: Child }
impl Server {
    pub fn new(db: &Path) -> Server {
        let mut c = Command::new(EXE);
        c.arg("--db").arg(db).arg("--server").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let process = c.spawn().unwrap();
        // The file is there a moment before its line is.
        assert!(soon(|| std::fs::read_to_string(db.join("m.server")).is_ok_and(|t| t.ends_with(".\n"))), "the server does not start");
        Server { db: db.to_path_buf(), process }
    }
    /// The exit codes of `--stop` and of the server.
    pub fn stop(&mut self) -> (i32, i32) {
        let s = Command::new(EXE).arg("--db").arg(&self.db).arg("--stop").stderr(Stdio::null()).status().unwrap();
        (s.code().unwrap_or(-1), finish(&mut self.process, Duration::from_secs(20)))
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        if self.process.try_wait().is_ok_and(|s| s.is_some()) { return }
        self.stop();
    }
}
