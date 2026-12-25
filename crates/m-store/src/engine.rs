//! Transactions over any ordered tree. Both stores are this engine; they differ in the tree and the log.
//!
//! Optimistic: a transaction reads the live data, keeps its writes to itself and notes every key range whose content it
//! saw, gaps included. A writer that commits something inside such a range marks that transaction as lost at once, so a
//! transaction never sees two states of the database, and one that is still unmarked when it commits is as if it had run
//! at that moment. Commit order is therefore a serial order.
//!
//! Lock order: `writer`, then `shared`, then a transaction's `work`.
use crate::overlay::{Change, Overlay};
use crate::range::{after, after_tree, flat, to_after_tree, Ranges, END};
use crate::{Bytes, SRes, Store, StoreErr};
use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Bound::{Excluded, Included};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::{Duration, Instant};

/// Committed data. Ranges are half-open.
pub trait Tree: Send + Sync {
    fn get(&self, k: &[u8]) -> SRes<Option<Bytes>>;
    fn next(&self, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>>;
    fn prev(&self, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>>;
    fn apply(&mut self, c: Change);
}

/// Told of every commit, in order, before anyone can see it. An error stops the commit.
pub trait Log: Send {
    fn append(&mut self, c: &Change) -> SRes<()>;
    /// Writers must wait: too much is still to be moved to the database file.
    fn full(&self) -> bool { false }
}
pub struct NoLog;
impl Log for NoLog {
    fn append(&mut self, _: &Change) -> SRes<()> { Ok(()) }
}

/// Lost this often, a transaction runs with other writers held off (YottaDB: the fourth try).
const PATIENCE: u32 = 3;
/// Others are held off until the transaction has not called the store for this long; doubled with each further try. There
/// has to be an end to it: it may be waiting for a LOCK whose owner is waiting to write.
const IDLE: Duration = Duration::from_millis(500);

pub struct Engine<T, L> {
    shared: RwLock<Shared<T>>,
    writer: Mutex<Writer<L>>,
    /// The gate opened, or the log has room again.
    turn: Condvar,
    /// Length of the first encoded subscript.
    one_sub: fn(&[u8]) -> usize,
}

pub struct Shared<T> {
    pub tree: T,
    txs: HashMap<u32, Tx>,
    /// Restarts in a row, by job.
    tries: HashMap<u32, u32>,
    commits: u64,
}

pub struct Writer<L> {
    pub log: L,
    gate: Option<Gate>,
}
struct Gate {
    job: u32,
    idle: Duration,
    /// Last call, in milliseconds after `since`.
    seen: Arc<AtomicU64>,
    since: Instant,
}
impl Gate {
    /// How much longer it holds if its owner stays idle.
    fn left(&self) -> Duration {
        (self.since + Duration::from_millis(self.seen.load(Relaxed)) + self.idle).saturating_duration_since(Instant::now())
    }
}

struct Tx {
    /// Lost: something it read has changed.
    lost: AtomicBool,
    /// The interpreter has been told so. Only t_start, t_rollback to 0 and end_job are expected now.
    told: AtomicBool,
    /// This try holds others off; `Gate::seen` and `since`.
    gate: Option<(Arc<AtomicU64>, Instant)>,
    work: Mutex<Work>,
}
struct Work {
    /// One per $TLEVEL.
    levels: Vec<Overlay>,
    reads: Ranges,
}

thread_local! { static AT: Cell<(u64, bool)> = const { Cell::new((0, false)) }; }
/// For tests: the number of commits that this thread's last read or commit came after, and whether it was itself the last
/// of them.
#[doc(hidden)]
pub fn position() -> (u64, bool) { AT.get() }

/// A panic elsewhere (say in a caller's `add`) leaves our data whole: nothing in here panics half-way through a change.
fn whole<G>(r: Result<G, std::sync::PoisonError<G>>) -> G { r.unwrap_or_else(|e| e.into_inner()) }

impl Tx {
    fn check(&self) -> SRes<()> {
        if !self.lost.load(Relaxed) { return Ok(()) }
        self.told.store(true, Relaxed);
        Err(StoreErr::Restart)
    }
    fn open(&self) -> SRes<MutexGuard<'_, Work>> {
        self.check()?;
        if let Some((seen, since)) = &self.gate { seen.store(since.elapsed().as_millis() as u64, Relaxed) }
        Ok(whole(self.work.lock()))
    }
}

impl Work {
    fn top(&mut self) -> &mut Overlay { self.levels.last_mut().expect("a transaction has a level") }

    fn get<T: Tree>(&mut self, tree: &T, k: &[u8]) -> SRes<Option<Bytes>> {
        for l in self.levels.iter().rev() {
            if let Some(v) = l.get(k) { return Ok(v.cloned()) }
        }
        if self.reads.holding(k).is_none() { self.reads.add(k, &after(k)) }
        tree.get(k)
    }
    fn next<T: Tree>(&mut self, tree: &T, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> {
        let r = next_in(&mut self.levels, tree, lo, hi)?;
        match &r {
            Some(k) => self.reads.add(lo, &after(k)),
            None => self.reads.add(lo, hi),
        }
        Ok(r)
    }
    fn prev<T: Tree>(&mut self, tree: &T, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> {
        let r = prev_in(&mut self.levels, tree, lo, hi)?;
        self.reads.add(r.as_deref().unwrap_or(lo), hi);
        Ok(r)
    }
}

/// A loop that takes the first node and kills it leaves a trail of killed ranges. Once stepped over, the trail becomes
/// one range, or such a loop would take quadratic time. Safe because the reader notes the whole stretch as read.
const TRAIL: u32 = 4;

fn next_in<T: Tree>(levels: &mut [Overlay], tree: &T, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> {
    let Some((top, rest)) = levels.split_last_mut() else { return tree.next(lo, hi) };
    let (r, steps) = top.next(lo, hi, |a, b| next_in(rest, tree, a, b))?;
    if steps > TRAIL { top.dead.add(lo, r.as_deref().unwrap_or(hi)) }
    Ok(r)
}
fn prev_in<T: Tree>(levels: &mut [Overlay], tree: &T, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> {
    let Some((top, rest)) = levels.split_last_mut() else { return tree.prev(lo, hi) };
    let (r, steps) = top.prev(lo, hi, |a, b| prev_in(rest, tree, a, b))?;
    if steps > TRAIL { top.dead.add(&r.as_deref().map_or_else(|| lo.to_vec(), after), hi) }
    Ok(r)
}

/// Does `c` change anything in `reads`? Setting a node to the value it has and killing nothing do not count, as in
/// YottaDB (tests/data/tx.txt).
fn disturbs<T: Tree>(c: &Change, reads: &Ranges, tree: &T) -> bool {
    let sets = |k: &Bytes, v: &Bytes| reads.holding(k).is_some() && !matches!(tree.get(k), Ok(Some(old)) if old == *v);
    let kills = |lo: &[u8], hi: &[u8], but: &dyn Fn(&[u8]) -> bool| {
        reads.within(lo, hi).any(|(a, b)| {
            let mut at = a.to_vec();
            loop {
                match tree.next(&at, b) {
                    Ok(None) => return false,
                    Ok(Some(k)) if but(&k) => at = after(&k),
                    _ => return true,
                }
            }
        })
    };
    match c {
        Change::Set(k, v) => sets(k, v),
        Change::Kill(lo, hi) => kills(lo, hi, &|_| false),
        Change::Many(o) => {
            o.dead.iter().any(|(lo, hi)| kills(lo, hi, &|k| o.live.contains_key(k)))
                || if o.live.len() <= reads.len() {
                    o.live.iter().any(|(k, v)| sets(k, v))
                } else {
                    let part = |lo, hi| o.live.range::<[u8], _>((Included(lo), Excluded(hi)));
                    reads.iter().any(|(lo, hi)| part(lo.as_slice(), hi.as_slice()).any(|(k, v)| sets(k, v)))
                }
        }
    }
}

impl<T: Tree> Shared<T> {
    fn get(&self, job: u32, k: &[u8]) -> SRes<Option<Bytes>> {
        AT.set((self.commits, false));
        match self.txs.get(&job) {
            Some(tx) => tx.open()?.get(&self.tree, k),
            None => self.tree.get(k),
        }
    }
    fn near(&self, job: u32, lo: &[u8], hi: &[u8], back: bool) -> SRes<Option<Bytes>> {
        AT.set((self.commits, false));
        match (self.txs.get(&job), back) {
            (Some(tx), false) => tx.open()?.next(&self.tree, lo, hi),
            (Some(tx), true) => tx.open()?.prev(&self.tree, lo, hi),
            (None, false) => self.tree.next(lo, hi),
            (None, true) => self.tree.prev(lo, hi),
        }
    }
    fn commit(&mut self, job: u32, c: Change) {
        for (j, tx) in &mut self.txs {
            if *j != job && !*tx.lost.get_mut() && disturbs(&c, &whole(tx.work.get_mut()).reads, &self.tree) {
                *tx.lost.get_mut() = true;
            }
        }
        self.tree.apply(c);
        self.commits += 1;
        AT.set((self.commits, true));
    }
}

impl<T: Tree, L: Log> Engine<T, L> {
    pub fn over(tree: T, log: L) -> Engine<T, L> {
        Engine {
            shared: RwLock::new(Shared { tree, txs: HashMap::new(), tries: HashMap::new(), commits: 0 }),
            writer: Mutex::new(Writer { log, gate: None }),
            turn: Condvar::new(),
            one_sub: m_value::subs::len_one,
        }
    }
    /// With another way to tell where an encoded subscript ends, for tests that use their own keys.
    pub fn with_split(mut self, one_sub: fn(&[u8]) -> usize) -> Self {
        self.one_sub = one_sub;
        self
    }

    pub fn read(&self) -> RwLockReadGuard<'_, Shared<T>> { whole(self.shared.read()) }
    pub fn write(&self) -> RwLockWriteGuard<'_, Shared<T>> { whole(self.shared.write()) }
    pub fn writer(&self) -> MutexGuard<'_, Writer<L>> { whole(self.writer.lock()) }
    pub fn wake(&self) { self.turn.notify_all() }

    /// The right to commit, once nobody else holds writers off.
    fn my_turn(&self, job: u32) -> MutexGuard<'_, Writer<L>> {
        let mut w = self.writer();
        loop {
            let wait = match &w.gate {
                Some(g) if g.job != job && !g.left().is_zero() => g.left(),
                _ if w.log.full() => Duration::from_secs(1),
                Some(g) if g.job != job => {
                    w.gate = None;
                    return w;
                }
                _ => return w,
            };
            w = whole(self.turn.wait_timeout(w, wait)).0;
        }
    }

    fn change(&self, job: u32, c: Change) -> SRes<()> {
        if let Some(tx) = self.read().txs.get(&job) {
            let mut w = tx.open()?;
            match c {
                Change::Set(k, v) => w.top().set(k, v),
                Change::Kill(lo, hi) => w.top().kill(&lo, &hi),
                Change::Many(o) => w.top().absorb(o),
            }
            return Ok(());
        }
        let mut w = self.my_turn(job);
        w.log.append(&c)?;
        self.write().commit(job, c);
        Ok(())
    }

    /// Forgets the job's transaction. `lost` counts it as a try.
    fn drop_tx(&self, job: u32, lost: bool) {
        let gate = {
            let mut s = self.write();
            let Some(tx) = s.txs.remove(&job) else { return };
            if lost { *s.tries.entry(job).or_default() += 1 } else { s.tries.remove(&job); }
            tx.gate.is_some()
        };
        if gate { self.open_gate(job) }
    }
    fn open_gate(&self, job: u32) {
        let mut w = self.writer();
        if w.gate.as_ref().is_some_and(|g| g.job == job) { w.gate = None }
        drop(w);
        self.wake();
    }

    fn commit_outer(&self, job: u32) -> SRes<()> {
        let mut turn = None;
        loop {
            let mut s = self.write();
            let Some(tx) = s.txs.get_mut(&job) else { return Ok(()) };
            tx.check()?;
            let work = whole(tx.work.get_mut());
            if !work.levels[0].is_empty() {
                let Some(w) = &mut turn else {
                    drop(s);
                    turn = Some(self.my_turn(job));
                    continue;
                };
                // Others may read while the log is written; nobody can commit.
                let c = Change::Many(std::mem::take(&mut work.levels[0]));
                drop(s);
                let w: &mut MutexGuard<'_, Writer<L>> = w;
                let logged = w.log.append(&c);
                s = self.write();
                if let Err(e) = logged {
                    if let (Some(tx), Change::Many(o)) = (s.txs.get_mut(&job), c) { whole(tx.work.get_mut()).levels[0] = o }
                    return Err(e);
                }
                s.commit(job, c);
            } else {
                AT.set((s.commits, false));
            }
            let gate = s.txs.remove(&job).is_some_and(|t| t.gate.is_some());
            s.tries.remove(&job);
            drop(s);
            drop(turn);
            if gate { self.open_gate(job) }
            return Ok(());
        }
    }
}

impl<T: Tree, L: Log> Store for Engine<T, L> {
    fn get(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<Option<Bytes>> { self.read().get(job, &flat(name, key)) }
    fn set(&self, job: u32, name: &[u8], key: &[u8], val: &[u8]) -> SRes<()> {
        self.change(job, Change::Set(flat(name, key), val.to_vec()))
    }
    fn kill(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<()> {
        let k = flat(name, key);
        let end = after_tree(&k);
        self.change(job, Change::Kill(k, end))
    }
    fn kill_node(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<()> {
        let k = flat(name, key);
        let end = after(&k);
        self.change(job, Change::Kill(k, end))
    }
    fn data(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<u8> {
        let k = flat(name, key);
        let s = self.read();
        let node = s.get(job, &k)?.is_some();
        let below = s.near(job, &after(&k), &after_tree(&k), false)?.is_some();
        Ok(node as u8 + 10 * below as u8)
    }
    fn order(&self, job: u32, name: &[u8], parent: &[u8], last: &[u8], back: bool) -> SRes<Option<Bytes>> {
        let up = name.len() + 1 + parent.len();
        // From behind the parent itself to behind all that is under it. `last` cuts off the part that was already seen.
        let mut lo = Vec::with_capacity(up + last.len() + 1);
        lo.extend_from_slice(name);
        lo.push(0);
        lo.extend_from_slice(parent);
        let mut hi = after_tree(&lo);
        if last.is_empty() {
            lo.push(0);
        } else if back {
            hi = [&lo, last].concat();
            lo.push(0);
        } else {
            lo.extend_from_slice(last);
            to_after_tree(&mut lo);
        }
        let Some(mut k) = self.read().near(job, &lo, &hi, back)? else { return Ok(None) };
        k.drain(..up);
        let n = (self.one_sub)(&k);
        k.truncate(n);
        Ok(Some(k))
    }
    fn query(&self, job: u32, name: &[u8], key: &[u8], back: bool) -> SRes<Option<(Bytes, Bytes)>> {
        let k = flat(name, key);
        let root = flat(name, b"");
        let s = self.read();
        let r = if back { s.near(job, &root, &k, true) } else { s.near(job, &after(&k), &after_tree(&root), false) };
        let Some(mut k) = r? else { return Ok(None) };
        let v = s.get(job, &k)?.unwrap_or_default();
        k.drain(..root.len());
        Ok(Some((k, v)))
    }
    fn order_name(&self, job: u32, name: &[u8], back: bool) -> SRes<Option<Bytes>> {
        let (lo, hi) = match (name.is_empty(), back) {
            (true, _) => (vec![], END.to_vec()),
            (false, false) => (after_tree(&flat(name, b"")), END.to_vec()),
            (false, true) => (vec![], flat(name, b"")),
        };
        let Some(mut k) = self.read().near(job, &lo, &hi, back)? else { return Ok(None) };
        k.truncate(k.iter().position(|b| *b == 0).unwrap_or(k.len()));
        Ok(Some(k))
    }
    fn update(&self, job: u32, name: &[u8], key: &[u8], add: &mut dyn FnMut(Option<&[u8]>) -> Bytes) -> SRes<Bytes> {
        let k = flat(name, key);
        {
            let s = self.read();
            if let Some(tx) = s.txs.get(&job) {
                AT.set((s.commits, false));
                let mut w = tx.open()?;
                let new = add(w.get(&s.tree, &k)?.as_deref());
                w.top().set(k, new.clone());
                return Ok(new);
            }
        }
        let mut w = self.my_turn(job);
        let old = self.read().tree.get(&k)?;
        let new = add(old.as_deref());
        let c = Change::Set(k, new.clone());
        w.log.append(&c)?;
        self.write().commit(job, c);
        Ok(new)
    }

    fn t_start(&self, job: u32) -> SRes<()> {
        if let Some(tx) = self.read().txs.get(&job) {
            if !tx.told.load(Relaxed) {
                tx.open()?.levels.push(Overlay::default());
                return Ok(());
            }
        }
        self.drop_tx(job, true);
        let tries = self.read().tries.get(&job).copied().unwrap_or(0);
        // `turn` is kept until the transaction is registered, so that nobody commits between the two.
        let (mut turn, mut gate) = (None, None);
        if tries >= PATIENCE {
            let mut w = self.my_turn(job);
            let (seen, since) = (Arc::new(AtomicU64::new(0)), Instant::now());
            w.gate = Some(Gate { job, idle: IDLE * (1 << (tries - PATIENCE).min(12)), seen: seen.clone(), since });
            (turn, gate) = (Some(w), Some((seen, since)));
        }
        let work = Mutex::new(Work { levels: vec![Overlay::default()], reads: Ranges::default() });
        self.write().txs.insert(job, Tx { lost: false.into(), told: false.into(), gate, work });
        drop(turn);
        Ok(())
    }
    fn t_commit(&self, job: u32) -> SRes<()> {
        if let Some(tx) = self.read().txs.get(&job) {
            let mut w = tx.open()?;
            if w.levels.len() > 1 {
                let done = w.levels.pop().unwrap_or_default();
                w.top().absorb(done);
                return Ok(());
            }
        }
        self.commit_outer(job)
    }
    fn t_rollback(&self, job: u32, to_level: u32) -> SRes<()> {
        let told = {
            let s = self.read();
            let Some(tx) = s.txs.get(&job) else { return Ok(()) };
            if to_level > 0 {
                tx.open()?.levels.truncate(to_level as usize);
                return Ok(());
            }
            tx.told.load(Relaxed)
        };
        self.drop_tx(job, told);
        Ok(())
    }
    fn t_level(&self, job: u32) -> u32 {
        let s = self.read();
        let Some(tx) = s.txs.get(&job) else { return 0 };
        if tx.told.load(Relaxed) { return 0 }
        let n = whole(tx.work.lock()).levels.len();
        n as u32
    }
    fn t_restart(&self, job: u32) -> SRes<()> {
        self.drop_tx(job, true);
        Ok(())
    }
    fn end_job(&self, job: u32) {
        self.drop_tx(job, false);
        self.write().tries.remove(&job);
    }
}
