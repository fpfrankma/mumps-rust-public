//! Several jobs at once doing what a careless store gets wrong. Both stores, no knowledge of their insides.
mod util;
use m_store::engine::{Engine, Log};
use m_store::log::LogFile;
use m_store::mem::MemTree;
use m_store::overlay::Change;
use m_store::{DiskStore, LockName, Locks, MemStore, Options, SRes, Store, StoreErr};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::time::{Duration, Instant};
use util::{key, one_sub, sub};

const JOBS: u32 = 6;

fn on_both(name: &str, f: impl Fn(&dyn Store)) {
    f(&MemStore::new().with_split(one_sub));
    let d = std::env::temp_dir().join(format!("m-store-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    f(&DiskStore::open_split(&d, Options { move_at: 20_000, cache: 1 << 20, ..Options::default() }, Some(one_sub)).unwrap());
    std::fs::remove_dir_all(&d).unwrap();
}
/// Runs `body` as a transaction until it commits, as the interpreter does. Returns the number of tries.
fn transact(s: &dyn Store, job: u32, mut body: impl FnMut() -> SRes<()>) -> u32 {
    for tries in 1.. {
        match s.t_start(job).and_then(|_| body()).and_then(|_| s.t_commit(job)) {
            Ok(()) => return tries,
            Err(e) => assert_eq!(e, StoreErr::Restart),
        }
    }
    unreachable!()
}
fn num(v: Option<Vec<u8>>) -> i64 { v.map_or(0, |v| std::str::from_utf8(&v).unwrap().parse().unwrap()) }
fn jobs(f: impl Fn(u32) + Sync) { std::thread::scope(|t| for j in 1..=JOBS { let f = &f; t.spawn(move || f(j)); }) }

/// S ^N=^N+1 in a transaction, mixed with $INCREMENT outside of one.
#[test]
fn no_lost_update() {
    on_both("lost", |s| {
        jobs(|j| for i in 0..500 {
            if i % 5 == 0 { s.update(j, b"N", b"", &mut |o| (num(o.map(|o| o.to_vec())) + 1).to_string().into_bytes()).unwrap(); continue }
            transact(s, j, || {
                let n = num(s.get(j, b"N", b"")?);
                if i % 7 == 0 { std::thread::yield_now() }
                s.set(j, b"N", b"", (n + 1).to_string().as_bytes())
            });
        });
        assert_eq!(num(s.get(1, b"N", b"").unwrap()), 500 * JOBS as i64);
    });
}

/// Each job takes the next free number: the last one by $ORDER, plus one. A phantom gives two jobs the same number.
#[test]
fn no_phantom() {
    on_both("phantom", |s| {
        jobs(|j| for _ in 0..200 {
            transact(s, j, || {
                let last = s.order(j, b"Q", b"", b"", true)?.map_or(0, |k| std::str::from_utf8(&k[1..k.len() - 1]).unwrap().parse::<u32>().unwrap());
                std::thread::yield_now();
                let k = sub(&format!("{:06}", last + 1));
                let taken = num(s.get(j, b"Q", &k)?);
                s.set(j, b"Q", &k, (taken + 1).to_string().as_bytes())
            });
        });
        let (mut k, mut n) = (vec![], 0);
        while let Some((next, v)) = s.query(1, b"Q", &k, false).unwrap() { assert_eq!(v, b"1"); n += 1; k = next }
        assert_eq!(n, 200 * JOBS);
    });
}

/// Money moves between accounts; whoever adds them up must always find the same total, also in a transaction that is
/// about to be told to restart.
#[test]
fn no_mixed_view() {
    on_both("mixed", |s| {
        for a in 0..5 { s.set(1, b"M", &sub(&a.to_string()), b"100").unwrap() }
        let sum = |j| -> SRes<i64> {
            let (mut k, mut t) = (vec![], 0);
            while let Some(n) = s.order(j, b"M", b"", &k, false)? { t += num(s.get(j, b"M", &n)?); k = n }
            Ok(t)
        };
        jobs(|j| for i in 0..300u32 {
            if j <= 2 {
                transact(s, j, || { assert_eq!(sum(j)?, 500); Ok(()) });
                continue;
            }
            let (a, b) = (sub(&((i + j) % 5).to_string()), sub(&((i * j + 1) % 5).to_string()));
            transact(s, j, || {
                let x = num(s.get(j, b"M", &a)?);
                // Empty the account and open it again, so that the walk could also miss it.
                s.kill(j, b"M", &a)?;
                s.set(j, b"M", &a, (x - 1).to_string().as_bytes())?;
                let y = num(s.get(j, b"M", &b)?);
                s.set(j, b"M", &b, (y + 1).to_string().as_bytes())
            });
        });
        assert_eq!(sum(1).unwrap(), 500);
    });
}

/// Two doctors on call; each may leave if the other stays. Both may not leave.
#[test]
fn no_write_skew() {
    on_both("skew", |s| for _ in 0..200 {
        for d in ["1", "2"] { s.set(9, b"C", &sub(d), b"1").unwrap() }
        std::thread::scope(|t| for j in [1u32, 2] {
            t.spawn(move || transact(s, j, || {
                let on = num(s.get(j, b"C", &sub("1"))?) + num(s.get(j, b"C", &sub("2"))?);
                std::thread::yield_now();
                if on == 2 { s.kill(j, b"C", &sub(&j.to_string()))? }
                Ok(())
            }));
        });
        assert!(s.data(9, b"C", b"").unwrap() == 10);
    });
}

/// The fourth try holds other writers off. If it then waits for a LOCK whose owner is one of them, both must still finish.
#[test]
fn lock_inside_the_last_try() {
    let (s, l) = (MemStore::new().with_split(one_sub), Locks::default());
    let name = [LockName { global: true, name: b"L".to_vec(), key: vec![] }];
    let t = Instant::now();
    for _ in 0..3 {
        s.t_start(1).unwrap();
        s.get(1, b"X", b"").unwrap();
        s.update(2, b"X", b"", &mut |o| (num(o.map(|o| o.to_vec())) + 1).to_string().into_bytes()).unwrap();
        assert_eq!(s.t_commit(1), Err(StoreErr::Restart));
    }
    assert!(l.acquire(2, &name, None));
    std::thread::scope(|x| {
        s.t_start(1).unwrap();
        x.spawn(|| {
            std::thread::sleep(Duration::from_millis(50));
            s.set(2, b"Y", b"", b"1").unwrap();
            l.release_all(2);
        });
        assert!(l.acquire(1, &name, None));
        s.set(1, b"X", b"", b"done").unwrap();
        s.t_commit(1).unwrap();
    });
    assert_eq!((s.get(3, b"X", b"").unwrap(), s.get(3, b"Y", b"").unwrap()), (Some(b"done".to_vec()), Some(b"1".to_vec())));
    assert!(t.elapsed() < Duration::from_secs(10));
}

/// TRESTART in a program counts as a try too.
#[test]
fn restarting_oneself() {
    let s = MemStore::new().with_split(one_sub);
    for _ in 0..3 { s.t_start(1).unwrap(); s.t_restart(1).unwrap(); }
    s.t_start(1).unwrap();
    s.get(1, b"X", &key(&["1"])).unwrap();
    std::thread::scope(|t| {
        let other = t.spawn(|| s.set(2, b"X", &key(&["1"]), b"1").unwrap());
        std::thread::sleep(Duration::from_millis(50));
        assert!(!other.is_finished(), "the other writer should be held off");
        s.t_commit(1).unwrap();
    });
}

struct Failing<'a>(&'a AtomicU32);
impl Log for Failing<'_> {
    fn append(&mut self, _: &Change) -> SRes<()> {
        if self.0.fetch_add(1, SeqCst) % 2 == 1 { Err(StoreErr::Io("disk full".into())) } else { Ok(()) }
    }
}
/// A commit that cannot be logged has not happened; the transaction is still open and can be tried again or rolled back.
#[test]
fn failing_log() {
    let calls = Box::leak(Box::new(AtomicU32::new(0)));
    let s = Engine::over(MemTree::default(), Failing(calls)).with_split(one_sub);
    s.set(1, b"A", b"", b"1").unwrap();
    assert!(matches!(s.set(1, b"A", b"", b"2"), Err(StoreErr::Io(_))));
    assert_eq!(s.get(2, b"A", b"").unwrap(), Some(b"1".to_vec()));
    calls.store(1, SeqCst);
    s.t_start(1).unwrap();
    s.kill(1, b"A", b"").unwrap();
    s.set(1, b"B", b"", b"3").unwrap();
    assert!(matches!(s.t_commit(1), Err(StoreErr::Io(_))));
    assert_eq!((s.t_level(1), s.get(2, b"A", b"").unwrap(), s.get(2, b"B", b"").unwrap()), (1, Some(b"1".to_vec()), None));
    assert_eq!((s.get(1, b"A", b"").unwrap(), s.get(1, b"B", b"").unwrap()), (None, Some(b"3".to_vec())));
    s.t_commit(1).unwrap();
    assert_eq!((s.get(2, b"A", b"").unwrap(), s.get(2, b"B", b"").unwrap()), (None, Some(b"3".to_vec())));
}

/// The log's own file stops taking data.
#[test]
fn unwritable_file() {
    let p = std::env::temp_dir().join(format!("m-store-log-{}", std::process::id()));
    let mut l = LogFile::create(&p, 0, false, 1 << 20, None).unwrap();
    let set = |i: u32| Change::Set(b"A\0".to_vec(), i.to_string().into_bytes());
    l.append(&set(1)).unwrap();
    l.replace_file(std::fs::File::open(&p).unwrap());
    assert!(matches!(l.append(&set(2)), Err(StoreErr::Io(_))));
    assert!(matches!(l.append(&set(3)), Err(StoreErr::Io(_))));
    drop(l);
    let mut n = 0;
    assert_eq!(m_store::log::replay(&p, 0, |_| { n += 1; Ok(()) }), Ok(1));
    assert_eq!(n, 1);
    std::fs::remove_file(&p).unwrap();
}
