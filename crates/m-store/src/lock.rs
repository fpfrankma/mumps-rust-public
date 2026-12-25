//! LOCK. Names are hierarchical: a lock on ^A(1) conflicts with ^A, ^A(1) and ^A(1,2) held by another job.
//!
//! What the caller does, as YottaDB does it (tests/data/locks.txt):
//! - `LOCK x` without a plus is `release_all`, then `acquire`; the old locks stay gone if it times out. A name given twice
//!   in such a list counts once, so pass it once. In `LOCK +(x,x)` it counts twice.
//! - A lock held before the outermost TSTART cannot be released inside the transaction (error TPLOCK).
//! - TROLLBACK and a restart release the locks taken since that TSTART: compare `list` then and now and `release` the
//!   difference, naming a lock as often as its count has grown.
//! - Deadlocked jobs without a timeout wait for ever.
use std::collections::{BTreeMap, VecDeque};
use std::ops::Bound::{Excluded, Included, Unbounded};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// `global` tells ^A from A. `key` as in `Store`.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct LockName { pub global: bool, pub name: Vec<u8>, pub key: Vec<u8> }

#[derive(Default)]
pub struct Locks(Mutex<Table>);

/// Two jobs never hold the same name, so one owner per name is enough.
#[derive(Default)]
struct Table {
    held: BTreeMap<LockName, Held>,
    /// In order of arrival.
    waiting: VecDeque<Waiter>,
    clock: u64,
}
struct Held { job: u32, count: u32, touched: u64 }
struct Waiter { id: u64, job: u32, names: Vec<LockName>, got: bool, bell: Arc<Condvar> }

impl Locks {
    /// All of `names` or none. `None` waits for ever. Returns whether it got them. Counts are per job and name.
    pub fn acquire(&self, job: u32, names: &[LockName], timeout: Option<Duration>) -> bool {
        let mut t = self.table();
        if t.free(job, names) {
            t.take(job, names);
            return true;
        }
        if timeout.is_some_and(|d| d.is_zero()) { return false }
        let until = timeout.and_then(|d| Instant::now().checked_add(d));
        let bell = Arc::new(Condvar::new());
        let id = t.tick();
        t.waiting.push_back(Waiter { id, job, names: names.to_vec(), got: false, bell: bell.clone() });
        loop {
            let left = until.map(|u| u.saturating_duration_since(Instant::now()));
            let Some(i) = t.waiting.iter().position(|w| w.id == id) else { return false };
            if t.waiting[i].got || left.is_some_and(|d| d.is_zero()) {
                return t.waiting.remove(i).is_some_and(|w| w.got);
            }
            t = match left {
                Some(d) => bell.wait_timeout(t, d).unwrap_or_else(|e| e.into_inner()).0,
                None => bell.wait(t).unwrap_or_else(|e| e.into_inner()),
            };
        }
    }

    /// One count off each of `names`; a name the job does not hold is ignored.
    pub fn release(&self, job: u32, names: &[LockName]) {
        let mut t = self.table();
        for n in names {
            let now = t.tick();
            let Some(h) = t.held.get_mut(n).filter(|h| h.job == job) else { continue };
            h.count -= 1;
            h.touched = now;
            if h.count == 0 { t.held.remove(n); }
        }
        t.serve();
    }

    /// `LOCK` without names, and the end of a job.
    pub fn release_all(&self, job: u32) {
        let mut t = self.table();
        t.held.retain(|_, h| h.job != job);
        t.serve();
    }

    /// For ^$LOCK and ZSHOW "L": name, holder, count. Last touched first, as ZSHOW has it.
    pub fn list(&self) -> Vec<(LockName, u32, u32)> {
        let t = self.table();
        let mut v: Vec<_> = t.held.iter().collect();
        v.sort_by_key(|(_, h)| std::cmp::Reverse(h.touched));
        v.into_iter().map(|(n, h)| (n.clone(), h.job, h.count)).collect()
    }

    /// How many jobs stand in line.
    pub fn waiting(&self) -> usize { self.table().waiting.len() }

    fn table(&self) -> MutexGuard<'_, Table> { self.0.lock().unwrap_or_else(|e| e.into_inner()) }
}

impl Table {
    fn tick(&mut self) -> u64 {
        self.clock += 1;
        self.clock
    }
    fn free(&self, job: u32, names: &[LockName]) -> bool { !names.iter().any(|n| self.blocked(job, n)) }

    /// Does another job hold `n`, something above it or something below it?
    fn blocked(&self, job: u32, n: &LockName) -> bool {
        let same = |k: &LockName| k.global == n.global && k.name == n.name;
        let below = self.held.range((Excluded(n), Unbounded)).take_while(|(k, _)| same(k) && k.key.starts_with(&n.key));
        if below.into_iter().any(|(_, h)| h.job != job) { return true }
        // `n` itself and what is above it are the prefixes of its key. Look at the last lock up to `probe`; if it is no
        // prefix, none can lie between it and the part it has in common with `n`.
        let mut probe = n.clone();
        while let Some((k, h)) = self.held.range((Unbounded, Included(&probe))).next_back() {
            if !same(k) { return false }
            if n.key.starts_with(&k.key) {
                if h.job != job { return true }
                if k.key.is_empty() { return false }
                probe.key.truncate(k.key.len() - 1);
            } else {
                let common = k.key.iter().zip(&n.key).take_while(|(a, b)| a == b).count();
                probe.key.truncate(common);
            }
        }
        false
    }

    fn take(&mut self, job: u32, names: &[LockName]) {
        for n in names {
            let now = self.tick();
            let h = self.held.entry(n.clone()).or_insert(Held { job, count: 0, touched: 0 });
            h.count += 1;
            h.touched = now;
        }
    }

    /// Hands freed names to waiting jobs, the longest waiting first. The releasing job does it, so a job that says
    /// `LOCK ^A` while holding ^A lets a waiter go first.
    fn serve(&mut self) {
        for i in 0..self.waiting.len() {
            let w = &self.waiting[i];
            if w.got || !self.free(w.job, &w.names) { continue }
            let (job, names) = (w.job, w.names.clone());
            self.take(job, &names);
            self.waiting[i].got = true;
            self.waiting[i].bell.notify_one();
        }
    }
}
