//! What one or two jobs see, step by step, on the in-memory store.
mod util;
use m_store::{MemStore, Store, StoreErr};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use util::{key, one_sub, sub};

fn store() -> MemStore { MemStore::new().with_split(one_sub) }
fn put(s: &impl Store, job: u32, subs: &[&str], v: &str) { s.set(job, b"A", &key(subs), v.as_bytes()).unwrap() }
fn get(s: &impl Store, job: u32, subs: &[&str]) -> Option<String> {
    s.get(job, b"A", &key(subs)).unwrap().map(|v| String::from_utf8(v).unwrap())
}
/// All subscripts of a level, by $ORDER.
fn walk(s: &impl Store, job: u32, parent: &[&str], back: bool) -> Result<Vec<String>, StoreErr> {
    let (mut at, mut out) = (vec![], vec![]);
    while let Some(n) = s.order(job, b"A", &key(parent), &at, back)? {
        out.push(String::from_utf8(n[1..n.len() - 1].to_vec()).unwrap());
        at = n;
    }
    Ok(out)
}

#[test]
fn tree() {
    let s = store();
    put(&s, 1, &["b", "x"], "1");
    put(&s, 1, &["b"], "2");
    put(&s, 1, &["c", "y", "z"], "3");
    put(&s, 1, &["a"], "4");
    s.set(1, b"AB", b"", b"root").unwrap();
    assert_eq!(walk(&s, 1, &[], false).unwrap(), ["a", "b", "c"]);
    assert_eq!(walk(&s, 1, &[], true).unwrap(), ["c", "b", "a"]);
    assert_eq!(walk(&s, 1, &["c"], false).unwrap(), ["y"]);
    let d = |subs: &[&str]| s.data(1, b"A", &key(subs)).unwrap();
    assert_eq!((d(&[]), d(&["a"]), d(&["b"]), d(&["c"]), d(&["q"])), (10, 1, 11, 10, 0));
    assert_eq!(s.query(1, b"A", b"", false).unwrap(), Some((key(&["a"]), b"4".to_vec())));
    assert_eq!(s.query(1, b"A", &key(&["b"]), false).unwrap(), Some((key(&["b", "x"]), b"1".to_vec())));
    assert_eq!(s.query(1, b"A", &key(&["b"]), true).unwrap(), Some((key(&["a"]), b"4".to_vec())));
    assert_eq!(s.query(1, b"A", &key(&["c", "y", "z"]), false).unwrap(), None);
    assert_eq!(s.order_name(1, b"", false).unwrap(), Some(b"A".to_vec()));
    assert_eq!(s.order_name(1, b"A", false).unwrap(), Some(b"AB".to_vec()));
    assert_eq!(s.order_name(1, b"AB", false).unwrap(), None);
    assert_eq!(s.order_name(1, b"", true).unwrap(), Some(b"AB".to_vec()));
    assert_eq!(s.order_name(1, b"AB", true).unwrap(), Some(b"A".to_vec()));
    s.kill_node(1, b"A", &key(&["b"])).unwrap();
    assert_eq!((d(&["b"]), get(&s, 1, &["b", "x"])), (10, Some("1".into())));
    s.kill(1, b"A", b"").unwrap();
    assert_eq!((d(&[]), s.order_name(1, b"", false).unwrap()), (0, Some(b"AB".to_vec())));
}

#[test]
fn levels() {
    let s = store();
    for k in ["a", "b", "c"] { put(&s, 1, &[k, "1"], k) }
    s.t_start(1).unwrap();
    s.kill(1, b"A", &key(&["b"])).unwrap();
    put(&s, 1, &["b", "2"], "new");
    assert_eq!(walk(&s, 1, &["b"], false).unwrap(), ["2"]);
    s.t_start(1).unwrap();
    s.kill(1, b"A", b"").unwrap();
    put(&s, 1, &["d"], "d");
    assert_eq!((s.t_level(1), walk(&s, 1, &[], false).unwrap()), (2, vec!["d".to_string()]));
    // Others see nothing of it, and only what was there before.
    assert_eq!(walk(&s, 2, &["b"], false).unwrap(), ["1"]);
    s.t_rollback(1, 1).unwrap();
    assert_eq!((s.t_level(1), walk(&s, 1, &[], true).unwrap()), (1, vec!["c".into(), "b".into(), "a".to_string()]));
    s.t_start(1).unwrap();
    put(&s, 1, &["b", "3"], "x");
    s.t_commit(1).unwrap();
    assert_eq!((s.t_level(1), get(&s, 2, &["b", "3"])), (1, None));
    s.t_commit(1).unwrap();
    assert_eq!((s.t_level(1), walk(&s, 2, &["b"], false).unwrap()), (0, vec!["2".into(), "3".to_string()]));
    s.t_start(1).unwrap();
    s.kill(1, b"A", b"").unwrap();
    s.end_job(1);
    assert_eq!((s.t_level(1), walk(&s, 1, &[], false).unwrap().len()), (0, 3));
}

/// Job 1 reads in a transaction and also writes elsewhere; job 2 changes something. Must job 1 start again?
fn loses(read: impl Fn(&MemStore), other: impl Fn(&MemStore)) -> bool {
    let s = store();
    for k in ["a", "c", "e"] { put(&s, 9, &[k], k) }
    s.t_start(1).unwrap();
    read(&s);
    put(&s, 1, &["z"], "1");
    other(&s);
    match s.t_commit(1) {
        Ok(()) => false,
        Err(e) => {
            assert_eq!((e, s.t_level(1), get(&s, 2, &["z"])), (StoreErr::Restart, 0, None));
            assert_eq!(s.set(1, b"A", b"", b"stray"), Err(StoreErr::Restart), "nothing may slip out of a lost transaction");
            true
        }
    }
}

#[test]
fn conflicts() {
    let read_c = |s: &MemStore| { get(s, 1, &["c"]); };
    let next_a = |s: &MemStore| { s.order(1, b"A", b"", &sub("a"), false).unwrap(); };
    let prev_e = |s: &MemStore| { s.order(1, b"A", b"", &sub("e"), true).unwrap(); };
    let data_q = |s: &MemStore| { s.data(1, b"A", &key(&["q"])).unwrap(); };
    let query_c = |s: &MemStore| { s.query(1, b"A", &key(&["c"]), false).unwrap(); };
    let names = |s: &MemStore| { s.order_name(1, b"A", false).unwrap(); };
    let set = |k: &'static [&'static str]| move |s: &MemStore| put(s, 2, k, "new");
    let set_c = |v: &'static str| move |s: &MemStore| put(s, 2, &["c"], v);
    let in_tx = |s: &MemStore, f: fn(&MemStore)| { s.t_start(2).unwrap(); f(s); s.t_commit(2).unwrap() };
    let kill_c = |s: &MemStore| s.kill(2, b"A", &key(&["c"])).unwrap();
    assert!(loses(read_c, set(&["c"])));
    assert!(loses(read_c, kill_c));
    assert!(loses(read_c, |s| s.kill(2, b"A", b"").unwrap()));
    assert!(loses(read_c, |s| { s.update(2, b"A", &key(&["c"]), &mut |_| b"1".to_vec()).unwrap(); }));
    assert!(!loses(read_c, set(&["c", "below"])));
    assert!(!loses(read_c, set(&["d"])));
    // Phantoms: a node put into a gap that was seen to be empty.
    assert!(loses(next_a, set(&["b"])));
    assert!(!loses(next_a, set(&["a", "x", "y"])));
    assert!(loses(next_a, kill_c));
    assert!(!loses(next_a, set(&["d"])));
    assert!(loses(prev_e, set(&["d"])));
    assert!(loses(prev_e, set(&["c", "x"])));
    assert!(!loses(prev_e, set(&["b"])));
    assert!(loses(data_q, set(&["q", "x"])));
    assert!(loses(data_q, set(&["q"])));
    assert!(loses(query_c, set(&["d", "x"])));
    assert!(loses(names, |s| s.set(2, b"B", b"", b"").unwrap()));
    // Nothing changed, so no conflict.
    assert!(!loses(read_c, set_c("c")));
    assert!(loses(read_c, set_c("x")));
    assert!(!loses(next_a, |s| s.kill(2, b"A", &key(&["b"])).unwrap()));
    assert!(!loses(next_a, |s| in_tx(s, |s| { s.kill(2, b"A", &key(&["c"])).unwrap(); put(s, 2, &["c"], "c") })));
    assert!(loses(next_a, |s| in_tx(s, |s| { s.kill(2, b"A", b"").unwrap(); put(s, 2, &["a"], "a") })));
    // Blind writes of the same node do not conflict; a transaction does.
    assert!(!loses(|_| (), set(&["z"])));
    assert!(loses(read_c, |s| { s.t_start(2).unwrap(); put(s, 2, &["c"], "t"); s.t_commit(2).unwrap() }));
    assert!(!loses(read_c, |s| { s.t_start(2).unwrap(); put(s, 2, &["c"], "t"); s.t_rollback(2, 0).unwrap() }));
}

/// A job whose transaction loses every time gets its turn on the fourth try, however long that takes.
#[test]
fn patience() {
    for (reads, pause) in [(200, 50), (60, 15_000)] {
        let s = store();
        let (go, written) = (AtomicBool::new(true), AtomicU32::new(0));
        std::thread::scope(|t| {
            t.spawn(|| (0..).take_while(|_| go.load(Relaxed)).for_each(|i: u32| { put(&s, 2, &["n"], &i.to_string()); written.store(i + 1, Relaxed) }));
            let mut tries = 0;
            loop {
                tries += 1;
                s.t_start(1).unwrap();
                let r = (0..reads).try_for_each(|i| {
                    std::thread::sleep(std::time::Duration::from_micros(pause));
                    s.get(1, b"A", &key(&["n"])).map(drop)?;
                    // On a busy PC the other job may not get a turn by itself. Two writes: the first may have come before the read.
                    let seen = written.load(Relaxed);
                    while i == 0 && tries < 4 && written.load(Relaxed) < seen + 2 { std::thread::yield_now() }
                    Ok(())
                });
                if r.and_then(|_| s.t_commit(1)).is_ok() { break }
            }
            go.store(false, Relaxed);
            assert_eq!(tries, 4);
        });
    }
}

/// Taking the first entry of a queue over and over, inside one transaction.
#[test]
fn queue_in_a_transaction_is_not_quadratic() {
    let s = store();
    for i in 0..20_000 { put(&s, 1, &[&format!("{i:06}")], "") }
    s.t_start(1).unwrap();
    let t = std::time::Instant::now();
    let mut n = 0;
    while let Some(k) = s.order(1, b"A", b"", b"", n % 2 == 1).unwrap() {
        s.kill(1, b"A", &k).unwrap();
        n += 1;
    }
    assert_eq!(n, 20_000);
    assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
    s.t_commit(1).unwrap();
    assert_eq!(s.data(2, b"A", b"").unwrap(), 0);
}
