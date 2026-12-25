//! What all jobs share: the database, locks, routine sources and the job table. What belongs to one program is in session.rs.

use crate::dev::Devices;
use crate::job::Job;
use crate::session::Session;
use m_store::{lock::Locks, Store};
use m_value::Res;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

/// $ZVERSION. VistA's Kernel looks for "GT.M", a version above 6 and "Linux" and "x86".
pub const ZVERSION: &str = "GT.M V7.1-002 Linux x86_64";
/// Longest key of a global node, encoded subscripts only.
pub const MAX_KEY: usize = 1019;
/// Stack of a job's thread. Only address space until it is used.
const STACK: usize = 1 << 30;

type Source = (Option<(SystemTime, u64)>, Arc<[u8]>);

pub struct Engine {
    pub store: Arc<dyn Store>,
    pub locks: Locks,
    /// May a global have an empty subscript?
    pub null_subs: bool,
    pub empty_key: Vec<u8>,
    sources: Mutex<HashMap<PathBuf, Source>>,
    built_in: HashMap<Vec<u8>, Arc<[u8]>>,
    pub jobs: Mutex<BTreeMap<u32, JobInfo>>,
    ids: Mutex<Ids>,
}

/// Job numbers: the next one to try, and those that belong to a job or to one that is about to start.
struct Ids { next: u32, taken: HashSet<u32> }

pub struct JobInfo {
    pub halt: Arc<Halt>,
    pub started: SystemTime,
}

/// Why a job is to end although it has not finished.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The program it belongs to is gone, or `$ZSIGPROC(job,9)`: as if its process had been killed.
    Gone = 1,
    /// Somebody stops it, as `mupip stop` or `$ZSIGPROC(job,15)` do.
    Stopped = 2,
}

/// How others make a job end. It ends before its next line, or at once if it waits: no trap runs, its transaction is rolled
/// back and its locks are free.
pub struct Halt { why: AtomicU8, interrupt: Arc<AtomicBool> }

impl Halt {
    pub fn new(interrupt: Arc<AtomicBool>) -> Halt { Halt { why: AtomicU8::new(0), interrupt } }
    pub fn end(&self, why: Why) {
        // The first reason counts. It must be there before the interrupt, which makes the job look for it.
        let _ = self.why.compare_exchange(0, why as u8, SeqCst, SeqCst);
        self.interrupt.store(true, SeqCst);
    }
    pub fn why(&self) -> Option<Why> {
        match self.why.load(SeqCst) { 1 => Some(Why::Gone), 2 => Some(Why::Stopped), _ => None }
    }
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

impl Engine {
    pub fn new(store: Arc<dyn Store>) -> Engine {
        Engine {
            store, locks: Locks::default(), null_subs: false, empty_key: m_value::subs::encode(&[m_value::Val::empty()]),
            sources: Mutex::default(), built_in: crate::builtin::routines(), jobs: Mutex::default(),
            ids: Mutex::new(Ids { next: std::process::id().max(2), taken: HashSet::new() }),
        }
    }
    pub fn database_name(&self) -> Vec<u8> { b"mumps.dat".to_vec() }

    /// A number that no other job has. It is given back when the job ends.
    pub fn new_job_id(&self) -> u32 {
        let mut ids = lock(&self.ids);
        loop {
            let n = ids.next;
            ids.next = if n >= i32::MAX as u32 { 2 } else { n + 1 };
            if ids.taken.insert(n) { return n }
        }
    }
    /// The same for a program, whose job gets the number of its process if no other job has that.
    pub fn job_id_for(&self, process: u32) -> u32 {
        if process > 1 && lock(&self.ids).taken.insert(process) { process } else { self.new_job_id() }
    }

    /// Runs `f` as a job on a thread of its own with a stack that deep recursion cannot exhaust. Comes back when the job's
    /// devices are open, or with the reason why they are not.
    pub fn spawn<T: Send + 'static>(
        self: &Arc<Engine>, id: u32, ses: Arc<Session>, dev: impl FnOnce(&Session) -> Res<Devices> + Send + 'static, f: impl FnOnce(&mut Job) -> T + Send + 'static,
    ) -> Res<std::thread::JoinHandle<Option<T>>> {
        let eng = self.clone();
        let (tell, told) = std::sync::mpsc::channel();
        let run = move || {
            let dev = match dev(&ses) {
                Ok(d) => d,
                Err(e) => { lock(&eng.ids).taken.remove(&id); let _ = tell.send(Some(e)); return None }
            };
            let halt = Arc::new(Halt::new(dev.interrupt.clone()));
            let mut job = Job::new(eng.clone(), ses, id, dev, halt.clone());
            lock(&eng.jobs).insert(id, JobInfo { halt, started: SystemTime::now() });
            let _ = tell.send(None);
            // A bug in here ends this job only: its locks and transaction must not stay behind and hold up the others.
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&mut job))).ok();
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job.end()));
            lock(&eng.jobs).remove(&id);
            lock(&eng.ids).taken.remove(&id);
            out
        };
        let started = std::thread::Builder::new().name(format!("job {id}")).stack_size(STACK).spawn(run);
        let t = started.map_err(|_| { lock(&self.ids).taken.remove(&id); m_value::MErr::new(crate::codes::JOBFAIL) })?;
        match told.recv() {
            Ok(Some(why)) => Err(why),
            _ => Ok(t),
        }
    }

    /// The source of a routine from the first folder that has it. Files are read again only when they have changed.
    pub fn source(&self, name: &[u8], dirs: &[PathBuf]) -> Option<(Option<PathBuf>, Arc<[u8]>)> {
        let file = file_name(name)?;
        for d in dirs {
            let p = d.join(&file);
            if let Some(s) = self.read(&p) { return Some((Some(p), s)) }
        }
        self.built_in.get(name).map(|s| (None, s.clone()))
    }
    pub fn read(&self, p: &Path) -> Option<Arc<[u8]>> {
        let m = std::fs::metadata(p).ok().filter(|m| m.is_file())?;
        let stamp = m.modified().ok().map(|t| (t, m.len()));
        // A file written twice within the clock's resolution keeps its stamp, so young files are always read.
        let young = stamp.and_then(|(t, _)| t.elapsed().ok()).is_none_or(|e| e.as_secs() < 3);
        if let Some((s, b)) = lock(&self.sources).get(p) { if *s == stamp && !young { return Some(b.clone()) } }
        let b: Arc<[u8]> = std::fs::read(p).ok()?.into();
        lock(&self.sources).insert(p.to_path_buf(), (stamp, b.clone()));
        Some(b)
    }
}

/// `%X` lives in `_X.m`. Nothing that could leave the folder is a routine name.
pub fn file_name(name: &[u8]) -> Option<String> {
    let ok = !name.is_empty() && name.iter().enumerate().all(|(i, c)| c.is_ascii_alphanumeric() || (i == 0 && *c == b'%'));
    ok.then(|| format!("{}.m", String::from_utf8_lossy(name).replace('%', "_")))
}
