//! Bytes on their way out of the process: the standard output with its buffer, and the names of the standard handles.

use super::codes;
use m_value::Res;
use std::fs::File;
use std::io::{self, Write};
use std::mem::ManuallyDrop;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// Standard input (0) or output (1) as a plain file. Rust's own `stdout()` refuses bytes that are not UTF-8 on a console.
#[cfg(unix)]
pub fn std_file(n: i32) -> File {
    use std::os::fd::FromRawFd;
    // SAFETY: descriptors 0 and 1 stay open for the life of the process; nobody else closes them.
    unsafe { File::from_raw_fd(n) }
}
#[cfg(windows)]
pub fn std_file(n: i32) -> File {
    use std::os::windows::io::{AsRawHandle, FromRawHandle};
    let h = if n == 0 { io::stdin().as_raw_handle() } else { io::stdout().as_raw_handle() };
    // SAFETY: the standard handles stay open for the life of the process; nobody else closes them.
    unsafe { File::from_raw_handle(h) }
}

/// Standard input that stays open when its reader is done.
pub struct Stdin(ManuallyDrop<File>);
impl Stdin {
    pub fn new() -> Stdin { Stdin(ManuallyDrop::new(std_file(0))) }
}
impl io::Read for Stdin {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { self.0.read(b) }
}

struct Buf {
    data: Vec<u8>,
    to: Box<dyn Write + Send>,
    /// Turn every LF into CR LF, as a terminal driver does.
    crlf: bool,
    failed: Option<io::Error>,
}

impl Buf {
    fn put(&mut self, b: &[u8]) {
        if !self.crlf { return self.data.extend_from_slice(b) }
        for part in b.split_inclusive(|c| *c == b'\n') {
            match part.split_last() {
                Some((b'\n', rest)) => { self.data.extend_from_slice(rest); self.data.extend_from_slice(b"\r\n") }
                _ => self.data.extend_from_slice(part),
            }
        }
    }
    fn flush(&mut self) {
        if self.data.is_empty() { return }
        if let Err(e) = self.to.write_all(&self.data) { self.failed = Some(e) }
        self.data.clear();
    }
}

/// A program's standard output. Several threads may write: the job, the thread that echoes type-ahead, and a helper that
/// pushes out what has waited for a few milliseconds, so that a busy program's output still shows up.
#[derive(Clone)]
pub struct Stdout(Arc<(Mutex<Buf>, Condvar)>);

impl Stdout {
    pub fn new(to: Box<dyn Write + Send>, crlf: bool) -> Stdout {
        let me = Stdout(Arc::new((Mutex::new(Buf { data: vec![], to, crlf, failed: None }), Condvar::new())));
        let weak = Arc::downgrade(&me.0);
        let _ = std::thread::Builder::new().name("flush".into()).stack_size(64 << 10).spawn(move || {
            while let Some(s) = weak.upgrade() {
                let g = lock(&s.0);
                let wait = s.1.wait_timeout_while(g, Duration::from_secs(1), |b| b.data.is_empty());
                let some = wait.map(|(b, _)| !b.data.is_empty()).unwrap_or(false);
                if some {
                    std::thread::sleep(Duration::from_millis(10));
                    lock(&s.0).flush();
                }
            }
        });
        me
    }

    pub fn put(&self, b: &[u8]) -> Res<()> {
        let mut g = lock(&self.0 .0);
        if let Some(e) = g.failed.take() { return Err(codes::sys(&e)) }
        let first = g.data.is_empty();
        g.put(b);
        if g.data.len() > 16 << 10 { g.flush() }
        drop(g);
        if first { self.0 .1.notify_one() }
        Ok(())
    }

    pub fn flush(&self) -> Res<()> {
        let mut g = lock(&self.0 .0);
        g.flush();
        g.failed.take().map_or(Ok(()), |e| Err(codes::sys(&e)))
    }
}

/// A poisoned lock only means that another thread panicked while it held plain bytes.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
