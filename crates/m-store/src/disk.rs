//! The store on disk: a folder with `base.redb`, the database file, and `log.N`, what is not yet in it.
//!
//! A commit is appended to the log and applied to an overlay in memory. When the log has grown enough, a thread moves
//! the overlay into the file in one redb transaction, which also records the number of the last commit it contains.
//! Only then is the old log deleted. At the start, the commits the file does not contain are read back from the logs.
//!
//! The file is made as `base.new` and renamed when it is complete.
//!
//! What survives: every commit that was reported, if the process dies at any moment. After a power cut the database is
//! as it was after some earlier commit, normally about a second back (`SYNC_EVERY`); with `Options::sync`, after the last one.
//!
//! One process at a time: redb locks its file.
use crate::ahead::{near, new_id};
use crate::engine::{Engine, Tree};
use crate::log::{first, io_err, replay, Call, LogFile};
use crate::overlay::{remove_range, Change, Overlay};
use crate::{Bytes, SRes, Store};
use redb::{Database, ReadOnlyTable, ReadableDatabase, ReadableTable, TableDefinition};
#[cfg(unix)]
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

const NODES: TableDefinition<&[u8], &[u8]> = TableDefinition::new("nodes");
const META: TableDefinition<&str, u64> = TableDefinition::new("meta");
const SYNC_EVERY: Duration = Duration::from_secs(1);

#[derive(Clone, Debug)]
pub struct Options {
    /// Sync the log to the disk at every commit. Off, a commit survives the death of the process but perhaps not a power
    /// cut, which is more than YottaDB promises without journaling.
    pub sync: bool,
    /// Size of the log in bytes at which its content moves to the database file.
    pub move_at: u64,
    /// Memory for pages of the database file.
    pub cache: usize,
}
impl Default for Options {
    fn default() -> Options { Options { sync: false, move_at: 32 << 20, cache: 256 << 20 } }
}

pub struct DiskStore {
    inner: Arc<Inner>,
    call: Sender<Call>,
    mover: Option<JoinHandle<()>>,
}
struct Inner {
    engine: Engine<DiskTree, LogFile>,
    db: Database,
    dir: PathBuf,
    opt: Options,
}

/// Newest first: `mem`, `old`, `base`. `old` is on its way into the file and no longer changes.
pub struct DiskTree {
    mem: Overlay,
    old: Option<Arc<Overlay>>,
    base: Base,
}
/// The database file as it was after a move, and a name for that state. It never changes; the next move makes another one.
struct Base { nodes: ReadOnlyTable<&'static [u8], &'static [u8]>, id: u64 }

impl DiskTree {
    fn base_near(&self, lo: &[u8], hi: &[u8], back: bool) -> SRes<Option<Bytes>> {
        near(self.base.id, lo, hi, back, |bound, n, give| {
            let nodes = &self.base.nodes;
            let mut r = if back { nodes.range(..bound) } else { nodes.range(bound..) }.map_err(io_err)?;
            for _ in 0..n {
                let Some(node) = (if back { r.next_back() } else { r.next() }) else { break };
                give(node.map_err(io_err)?.0.value());
            }
            Ok(())
        })
    }
    /// Below `mem`.
    fn settled_next(&self, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> {
        match &self.old {
            Some(o) => Ok(o.next(lo, hi, |a, b| self.base_near(a, b, false))?.0),
            None => self.base_near(lo, hi, false),
        }
    }
    fn settled_prev(&self, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> {
        match &self.old {
            Some(o) => Ok(o.prev(lo, hi, |a, b| self.base_near(a, b, true))?.0),
            None => self.base_near(lo, hi, true),
        }
    }
    /// A killed range is joined to its neighbours if nothing lies between them further down. A queue that is emptied
    /// from the front would otherwise leave thousands of ranges for each $ORDER to step over.
    fn kill(&mut self, lo: &[u8], hi: &[u8]) {
        remove_range(&mut self.mem.live, lo, hi);
        if self.mem.dead.holding(lo).is_some_and(|(_, e)| e >= hi) { return }
        let nothing = |a: &[u8], b: &[u8]| matches!(self.settled_next(a, b), Ok(None));
        let from = self.mem.dead.before(lo).map(|r| r.1).filter(|e| *e < lo && nothing(e, lo)).unwrap_or(lo).to_vec();
        let to = self.mem.dead.from(hi).map(|r| r.0).filter(|s| nothing(hi, s)).unwrap_or(hi).to_vec();
        self.mem.dead.add(&from, &to);
    }
}

impl Tree for DiskTree {
    fn get(&self, k: &[u8]) -> SRes<Option<Bytes>> {
        if let Some(v) = self.mem.get(k) { return Ok(v.cloned()) }
        if let Some(v) = self.old.as_ref().and_then(|o| o.get(k)) { return Ok(v.cloned()) }
        Ok(self.base.nodes.get(k).map_err(io_err)?.map(|v| v.value().to_vec()))
    }
    fn next(&self, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> { Ok(self.mem.next(lo, hi, |a, b| self.settled_next(a, b))?.0) }
    fn prev(&self, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> { Ok(self.mem.prev(lo, hi, |a, b| self.settled_prev(a, b))?.0) }
    fn apply(&mut self, c: Change) {
        match c {
            Change::Set(k, v) => self.mem.set(k, v),
            Change::Kill(lo, hi) => self.kill(&lo, &hi),
            Change::Many(o) => {
                for (lo, hi) in o.dead.iter() { self.kill(lo, hi) }
                self.mem.live.extend(o.live);
            }
        }
    }
}

fn log_path(dir: &Path, n: u64) -> PathBuf { dir.join(format!("log.{n}")) }
fn logs(dir: &Path) -> SRes<Vec<u64>> {
    let mut v = vec![];
    for e in std::fs::read_dir(dir).map_err(io_err)? {
        let name = e.map_err(io_err)?.file_name();
        v.extend(name.to_str().and_then(|s| s.strip_prefix("log.")).and_then(|s| s.parse::<u64>().ok()));
    }
    v.sort();
    Ok(v)
}

impl DiskStore {
    pub fn open(dir: impl AsRef<Path>) -> SRes<DiskStore> { DiskStore::open_with(dir, Options::default()) }

    pub fn open_with(dir: impl AsRef<Path>, opt: Options) -> SRes<DiskStore> { DiskStore::open_split(dir, opt, None) }

    /// See `Engine::with_split`.
    pub fn open_split(dir: impl AsRef<Path>, opt: Options, split: Option<fn(&[u8]) -> usize>) -> SRes<DiskStore> {
        let dir = dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&dir).map_err(io_err)?;
        let base = dir.join("base.redb");
        if !base.try_exists().map_err(io_err)? {
            // Logs that do not begin with the first commit are the end of something whose beginning was in the file.
            for n in logs(&dir)? {
                match first(&log_path(&dir, n))? {
                    None => continue,
                    Some(1) => break,
                    Some(_) => return Err(io_err(format!("{} is missing, but there are logs that belong to it", base.display()))),
                }
            }
            make_base(&dir, &base)?;
        }
        let db = Database::builder().set_cache_size(opt.cache).open(&base).map_err(io_err)?;
        let mut seq = stored_seq(&db)?;
        let mut tree = DiskTree { mem: Overlay::default(), old: None, base: reader(&db)? };
        let mut last = 0;
        for n in logs(&dir)? {
            let from = seq;
            seq = replay(&log_path(&dir, n), seq, |o| { tree.apply(Change::Many(o)); Ok(()) })?;
            // Nothing new in it: already in the file, or cut off from the rest by a power cut. In the second case its
            // numbers will be given out again, so it must go before the next commit.
            if seq == from { std::fs::remove_file(log_path(&dir, n)).map_err(io_err)? }
            last = n;
        }
        let (call, calls) = channel();
        let pending = !tree.mem.is_empty();
        let log = LogFile::create(&log_path(&dir, last + 1), seq, opt.sync, opt.move_at, Some(call.clone())).map_err(io_err)?;
        let mut engine = Engine::over(tree, log);
        if let Some(f) = split { engine = engine.with_split(f) }
        let inner = Arc::new(Inner { engine, db, dir, opt });
        let mut mover = Mover { inner: inner.clone(), log: last + 1, moving: None, failed: false, synced: 0, call: call.clone() };
        if pending { let _ = call.send(Call::Move); }
        let mover = std::thread::Builder::new().name("m-store mover".into()).spawn(move || mover.run(calls)).map_err(io_err)?;
        Ok(DiskStore { inner, call, mover: Some(mover) })
    }
}

/// Everything goes into the file, so that the next start finds no log.
impl Drop for DiskStore {
    fn drop(&mut self) {
        let _ = self.call.send(Call::Stop);
        if let Some(m) = self.mover.take() { let _ = m.join(); }
    }
}

/// Makes the database file under another name. A process killed in the middle of it leaves a file that redb refuses to open;
/// here that is only `base.new`, which the next start makes again.
fn make_base(dir: &Path, base: &Path) -> SRes<()> {
    let new = dir.join("base.new");
    if new.try_exists().map_err(io_err)? { std::fs::remove_file(&new).map_err(io_err)? }
    let db = Database::builder().create(&new).map_err(io_err)?;
    stored_seq(&db)?;
    drop(db);
    std::fs::rename(&new, base).map_err(io_err)?;
    #[cfg(unix)]
    File::open(dir).and_then(|d| d.sync_all()).map_err(io_err)?;
    Ok(())
}

fn stored_seq(db: &Database) -> SRes<u64> {
    let w = db.begin_write().map_err(io_err)?;
    let seq = {
        w.open_table(NODES).map_err(io_err)?;
        let t = w.open_table(META).map_err(io_err)?;
        let v = t.get("seq").map_err(io_err)?;
        v.map(|v| v.value())
    };
    // New: make the tables, so that `reader` finds them.
    if seq.is_none() {
        w.open_table(META).map_err(io_err)?.insert("seq", 0).map_err(io_err)?;
        w.commit().map_err(io_err)?;
    }
    Ok(seq.unwrap_or(0))
}
fn reader(db: &Database) -> SRes<Base> {
    Ok(Base { nodes: db.begin_read().map_err(io_err)?.open_table(NODES).map_err(io_err)?, id: new_id() })
}

struct Mover {
    inner: Arc<Inner>,
    /// Number of the log now written to.
    log: u64,
    /// Taken out of `mem` but not yet in the file, with the number of its last commit.
    moving: Option<(Arc<Overlay>, u64)>,
    /// The last move did not finish and is tried again every second.
    failed: bool,
    /// Length of the log at the last sync.
    synced: u64,
    call: Sender<Call>,
}

impl Mover {
    fn run(&mut self, calls: Receiver<Call>) {
        loop {
            let last = match calls.recv_timeout(SYNC_EVERY) {
                Ok(Call::Move) => false,
                Ok(Call::Stop) | Err(RecvTimeoutError::Disconnected) => true,
                Err(RecvTimeoutError::Timeout) if !self.failed => {
                    self.sync();
                    continue;
                }
                Err(RecvTimeoutError::Timeout) => false,
            };
            let trouble = self.move_out().err();
            self.failed = trouble.is_some();
            self.inner.engine.writer().log.trouble = trouble;
            self.inner.engine.wake();
            if last { return }
        }
    }

    /// Limits what a power cut can take. Errors are left for the next commit or move to meet.
    fn sync(&mut self) {
        let (len, file) = {
            let w = self.inner.engine.writer();
            if self.synced == w.log.len { return }
            (w.log.len, w.log.handle())
        };
        if file.and_then(|f| f.sync_data()).is_ok() { self.synced = len }
    }

    fn move_out(&mut self) -> SRes<()> {
        let e = &self.inner.engine;
        if self.moving.is_none() {
            let mut w = e.writer();
            if w.log.is_empty() && e.read().tree.mem.is_empty() { return Ok(()) }
            let seq = w.log.seq;
            let path = log_path(&self.inner.dir, self.log + 1);
            w.log = LogFile::create(&path, seq, self.inner.opt.sync, self.inner.opt.move_at, Some(self.call.clone())).map_err(io_err)?;
            self.log += 1;
            self.synced = 0;
            let mut s = e.write();
            let old = Arc::new(std::mem::take(&mut s.tree.mem));
            s.tree.old = Some(old.clone());
            self.moving = Some((old, seq));
        }
        e.wake();
        let Some((old, seq)) = &self.moving else { return Ok(()) };
        self.inner.store(old, *seq)?;
        let base = reader(&self.inner.db)?;
        {
            let mut s = e.write();
            s.tree.base = base;
            s.tree.old = None;
        }
        self.moving = None;
        for n in logs(&self.inner.dir)? {
            if n < self.log { std::fs::remove_file(log_path(&self.inner.dir, n)).map_err(io_err)? }
        }
        Ok(())
    }
}

impl Inner {
    fn store(&self, o: &Overlay, seq: u64) -> SRes<()> {
        let mut w = self.db.begin_write().map_err(io_err)?;
        // Slower to commit, but a start after a crash need not read the whole file.
        w.set_quick_repair(true);
        {
            let mut t = w.open_table(NODES).map_err(io_err)?;
            for (lo, hi) in o.dead.iter() {
                t.retain_in(lo.as_slice()..hi.as_slice(), |_, _| false).map_err(io_err)?;
            }
            for (k, v) in &o.live {
                t.insert(k.as_slice(), v.as_slice()).map_err(io_err)?;
            }
            w.open_table(META).map_err(io_err)?.insert("seq", seq).map_err(io_err)?;
        }
        w.commit().map_err(io_err)
    }
}

macro_rules! same { ($($f:ident($($a:ident: $t:ty),*) -> $r:ty;)*) => {
    /// The engine does it all.
    impl Store for DiskStore { $(fn $f(&self, job: u32 $(, $a: $t)*) -> $r { self.inner.engine.$f(job $(, $a)*) })* }
}; }
same! {
    get(name: &[u8], key: &[u8]) -> SRes<Option<Bytes>>;
    set(name: &[u8], key: &[u8], val: &[u8]) -> SRes<()>;
    kill(name: &[u8], key: &[u8]) -> SRes<()>;
    kill_node(name: &[u8], key: &[u8]) -> SRes<()>;
    data(name: &[u8], key: &[u8]) -> SRes<u8>;
    order(name: &[u8], parent: &[u8], last: &[u8], back: bool) -> SRes<Option<Bytes>>;
    query(name: &[u8], key: &[u8], back: bool) -> SRes<Option<(Bytes, Bytes)>>;
    order_name(name: &[u8], back: bool) -> SRes<Option<Bytes>>;
    update(name: &[u8], key: &[u8], add: &mut dyn FnMut(Option<&[u8]>) -> Bytes) -> SRes<Bytes>;
    t_start() -> SRes<()>;
    t_commit() -> SRes<()>;
    t_rollback(to_level: u32) -> SRes<()>;
    t_level() -> u32;
    t_restart() -> SRes<()>;
    end_job() -> ();
}
