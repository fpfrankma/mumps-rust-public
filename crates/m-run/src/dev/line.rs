//! Keys on their way from the terminal to READ. A thread reads them as they are typed. While a READ is waiting they pass
//! untouched. At other times the thread does what a Unix terminal does for a program that is not looking: it echoes them,
//! lets Backspace edit the line, turns CR into LF, and gives the line to the next READ, which then echoes it again.

use super::console;
use super::out::{lock, Stdout};
use super::queue::{Got, Limit};
use std::collections::VecDeque;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::Duration;

const INTR: u8 = 3;
const EOT: u8 = 4;
const KILL: u8 = 21;
const ERASE: u8 = 127;

struct Keys {
    /// A READ is waiting.
    raw: bool,
    ready: VecDeque<u8>,
    /// The line being typed while nobody reads.
    edit: Vec<u8>,
    eof: bool,
    /// Ctrl-C stops the program (CENABLE).
    cenable: bool,
    /// Ctrl-C is an error (CTRAP). `trapped` tells the READ that it happened.
    ctrap: bool,
    trapped: bool,
    /// ZSYSTEM's process has the terminal.
    away: bool,
    out: Stdout,
    stop: Arc<AtomicBool>,
}

impl Keys {
    fn feed(&mut self, bytes: &[u8]) {
        // Ctrl-C empties the terminal's queues: what came together with it is not even shown.
        let at = bytes.iter().rposition(|c| *c == INTR);
        for &c in &bytes[at.unwrap_or(0)..] {
            match c {
                INTR => self.empty(),
                17 | 19 => {} // Ctrl-Q and Ctrl-S are the terminal's own
                _ if self.raw => self.ready.push_back(c),
                _ => self.cooked(c),
            }
        }
        // Last, because the job says at once that it is interrupted, and what was typed behind Ctrl-C is echoed before that.
        if at.is_some() { self.interrupt() }
    }

    fn empty(&mut self) {
        if !self.raw { self.show(b"^C") }
        self.ready.clear();
        self.edit.clear();
    }
    fn interrupt(&mut self) {
        if self.ctrap { self.trapped = true } else if self.cenable { self.stop.store(true, Ordering::Relaxed) }
    }

    fn cooked(&mut self, c: u8) {
        match c {
            b'\r' | b'\n' => { self.show(b"\n"); self.edit.push(b'\n'); self.line_done() }
            ERASE => { self.rub_out(); }
            KILL => while self.rub_out() {},
            EOT => self.line_done(),
            b'\t' | 32.. => { self.show(&[c]); self.edit.push(c) }
            _ => { self.show(&[b'^', c + 64]); self.edit.push(c) }
        }
    }

    fn line_done(&mut self) { self.ready.extend(self.edit.drain(..)) }

    fn rub_out(&mut self) -> bool {
        let Some(c) = self.edit.pop() else { return false };
        self.show(if c < 32 && c != b'\t' { b"\x08 \x08\x08 \x08" } else { b"\x08 \x08" });
        true
    }

    fn show(&self, b: &[u8]) { let _ = self.out.put(b); }
}

#[derive(Clone)]
pub struct Line(Arc<(Mutex<Keys>, Condvar)>);

impl Line {
    /// `console`: the keys come from this process's own console, which is asked in turns with other work.
    pub fn start(console: bool, from: Box<dyn Read + Send>, out: &Stdout, stop: &Arc<AtomicBool>) -> Line {
        let k = Keys { raw: false, ready: VecDeque::new(), edit: vec![], eof: false, cenable: true, ctrap: false, trapped: false,
            away: false, out: out.clone(), stop: stop.clone() };
        let all = Arc::new((Mutex::new(k), Condvar::new()));
        let weak = Arc::downgrade(&all);
        let _ = std::thread::Builder::new().name("keys".into()).stack_size(64 << 10).spawn(move || listen(&weak, console, from));
        Line(all)
    }

    /// READ begins or ends. A line half typed belongs to the READ.
    pub fn reading(&self, on: bool, drop_old: bool) {
        let mut k = lock(&self.0 .0);
        k.raw = on;
        if on { k.line_done() }
        if on && drop_old { k.ready.clear() }
    }

    pub fn next(&self, lim: &Limit) -> Result<u8, Got> {
        let mut k = lock(&self.0 .0);
        loop {
            if lim.stopped() || k.trapped { return Err(Got::Interrupt) }
            if let Some(c) = k.ready.pop_front() { return Ok(c) }
            if k.eof { return Err(Got::Eof) }
            if lim.over() { return Err(Got::Timeout) }
            k = self.0 .1.wait_timeout(k, lim.slice()).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    pub fn ctrl_c(&self, cenable: bool, ctrap: bool) {
        let mut k = lock(&self.0 .0);
        (k.cenable, k.ctrap) = (cenable, ctrap);
    }

    /// Did a trapped Ctrl-C arrive? Asking clears it.
    pub fn trapped(&self) -> bool { std::mem::take(&mut lock(&self.0 .0).trapped) }

    pub fn away(&self, on: bool) { lock(&self.0 .0).away = on }
}

fn listen(weak: &Weak<(Mutex<Keys>, Condvar)>, console: bool, mut from: Box<dyn Read + Send>) {
    let mut b = [0u8; 4096];
    loop {
        if console && !may_read(weak) { return }
        let read = if console { console::read(&mut from, &mut b) } else { from.read(&mut b) };
        let n = match read {
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => 0,
            Ok(n) => n,
        };
        let Some(all) = weak.upgrade() else { return };
        let mut k = lock(&all.0);
        if n == 0 { k.eof = true } else { k.feed(&b[..n]) }
        drop(k);
        all.1.notify_all();
        if n == 0 { return }
    }
}

/// Waits until a key is there and the terminal is ours. False: the job is gone.
fn may_read(weak: &Weak<(Mutex<Keys>, Condvar)>) -> bool {
    loop {
        let Some(all) = weak.upgrade() else { return false };
        let away = lock(&all.0).away;
        drop(all);
        if away { std::thread::sleep(Duration::from_millis(30)) } else if console::ready(50) { return true }
    }
}
