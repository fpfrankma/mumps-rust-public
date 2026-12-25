//! Bytes that arrive on a handle without a way to wait with a time limit: a thread reads them into a queue.

use super::out::lock;
use std::collections::VecDeque;
use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// What waiting for input came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Got { Data, Timeout, Eof, Interrupt }

/// How long one READ may wait: None is forever. `stop` is the job's interrupt flag.
#[derive(Clone)]
pub struct Limit {
    pub at: Option<Instant>,
    pub stop: Arc<AtomicBool>,
}

impl Limit {
    pub fn new(t: Option<Duration>, stop: &Arc<AtomicBool>) -> Limit {
        // A time too large for the clock is as good as forever.
        Limit { at: t.and_then(|t| Instant::now().checked_add(t)), stop: stop.clone() }
    }
    pub fn over(&self) -> bool { self.at.is_some_and(|a| Instant::now() >= a) }
    pub fn stopped(&self) -> bool { self.stop.load(Ordering::Relaxed) }
    /// Time to sleep before looking at the clock and the flag again.
    pub fn slice(&self) -> Duration {
        let most = Duration::from_millis(100);
        self.at.map_or(most, |a| a.saturating_duration_since(Instant::now()).min(most))
    }
}

#[derive(Default)]
struct Inner { data: VecDeque<u8>, eof: bool }

pub struct Queue(Arc<(Mutex<Inner>, Condvar)>);

/// The reading thread stops for a while when nobody takes what it has read.
const FULL: usize = 1 << 20;

impl Queue {
    pub fn new(mut from: impl Read + Send + 'static) -> Queue {
        let q = Arc::new((Mutex::new(Inner::default()), Condvar::new()));
        let weak = Arc::downgrade(&q);
        let _ = std::thread::Builder::new().name("input".into()).stack_size(128 << 10).spawn(move || {
            let mut b = vec![0u8; 32 << 10];
            loop {
                let n = match from.read(&mut b) {
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => 0,
                    Ok(n) => n,
                };
                let Some(q) = weak.upgrade() else { return };
                let mut g = lock(&q.0);
                while g.data.len() > FULL && n > 0 {
                    // The device may be gone; then the queue has no other owner.
                    if Arc::strong_count(&q) == 1 { return }
                    g = q.1.wait_timeout(g, Duration::from_millis(100)).unwrap_or_else(|e| e.into_inner()).0;
                }
                g.data.extend(&b[..n]);
                g.eof |= n == 0;
                drop(g);
                q.1.notify_all();
                if n == 0 { return }
            }
        });
        Queue(q)
    }

    /// Moves everything there is to `to`, waiting for the first byte.
    pub fn take(&self, to: &mut Vec<u8>, lim: &Limit) -> Got {
        let mut g = lock(&self.0 .0);
        loop {
            if !g.data.is_empty() {
                let (a, b) = g.data.as_slices();
                to.extend_from_slice(a);
                to.extend_from_slice(b);
                g.data.clear();
                self.0 .1.notify_all();
                return Got::Data;
            }
            // In this order: the input of a program that was killed ends as well, but its job must not see that.
            if lim.stopped() { return Got::Interrupt }
            if g.eof { return Got::Eof }
            if lim.over() { return Got::Timeout }
            g = self.0 .1.wait_timeout(g, lim.slice()).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}
