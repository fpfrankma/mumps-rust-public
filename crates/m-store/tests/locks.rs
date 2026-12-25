//! LOCK, against what YottaDB answered (data/locks.txt, made by data/ask_locks.py).
mod util;
use m_store::{LockName, Locks};
use std::sync::mpsc::channel;
use std::thread::{scope, sleep};
use std::time::{Duration, Instant};
use util::key;

const NOW: Option<Duration> = Some(Duration::ZERO);
/// "^A(1,2)" or "A".
fn n(s: &str) -> LockName {
    let (g, s) = s.strip_prefix('^').map_or((false, s), |r| (true, r));
    let (name, subs) = s.split_once('(').unwrap_or((s, ""));
    let subs: Vec<&str> = subs.trim_end_matches(')').split(',').filter(|x| !x.is_empty()).collect();
    LockName { global: g, name: name.into(), key: key(&subs) }
}
fn ns(s: &[&str]) -> Vec<LockName> { s.iter().map(|x| n(x)).collect() }
fn held(l: &Locks, job: u32) -> Vec<(LockName, u32)> {
    l.list().into_iter().filter(|x| x.1 == job).map(|x| (x.0, x.2)).collect()
}
fn is(l: &Locks, job: u32, want: &[(&str, u32)]) {
    assert_eq!(held(l, job), want.iter().map(|(a, c)| (n(a), *c)).collect::<Vec<_>>());
}
fn wait_until(f: impl Fn() -> bool) { while !f() { sleep(Duration::from_millis(1)) } }

#[test]
fn counts_and_order() {
    let l = Locks::default();
    assert!(l.acquire(1, &ns(&["^A"]), None) && l.acquire(1, &ns(&["^A", "^B", "^A"]), NOW));
    is(&l, 1, &[("^A", 3), ("^B", 1)]);
    l.release(1, &ns(&["^A", "^A"]));
    is(&l, 1, &[("^A", 1), ("^B", 1)]);
    l.release(1, &ns(&["^A(1)", "^Z", "^A"]));
    is(&l, 1, &[("^B", 1)]);
    l.release_all(1);
    // "order" in locks.txt
    for x in ["^B", "^A", "A(2)", "A(10)", "A(\"x\")", "A", "^A(1)"] { assert!(l.acquire(1, &ns(&[x]), None)) }
    is(&l, 1, &[("^A(1)", 1), ("A", 1), ("A(\"x\")", 1), ("A(10)", 1), ("A(2)", 1), ("^A", 1), ("^B", 1)]);
    l.release_all(1);
    for x in ["^A", "^A", "^B", "^C"] { l.acquire(1, &ns(&[x]), None); }
    l.release(1, &ns(&["^A"]));
    is(&l, 1, &[("^A", 1), ("^C", 1), ("^B", 1)]);
}

#[test]
fn hierarchy() {
    let l = Locks::default();
    l.acquire(1, &ns(&["^A(1)"]), None);
    for (x, ok) in [("^A(1)", false), ("^A(1,2)", false), ("^A", false), ("^A(1,2,3)", false), ("^A(2)", true), ("^A(12)", true),
        ("A(1)", true), ("^AA", true)] {
        assert_eq!(l.acquire(2, &ns(&[x]), NOW), ok, "{x}");
        l.release_all(2);
    }
    // Our own locks between the wanted name and the other job's must not hide it.
    l.release_all(1);
    l.acquire(1, &ns(&["^A(5)"]), None);
    l.acquire(2, &ns(&["^A(1)", "^A(3)", "^A(7)"]), None);
    assert!(!l.acquire(2, &ns(&["^A"]), NOW));
    l.release_all(1);
    l.acquire(1, &ns(&["^B"]), None);
    assert!(l.acquire(2, &ns(&["^A(5,1)", "^A(5,0,1)", "^A(5)"]), NOW) && !l.acquire(2, &ns(&["^B(5,1,1)"]), NOW));
}

/// `blocked` against the rule written down plainly.
#[test]
fn hierarchy_at_random() {
    let mut r = util::Rng::new(7);
    let name = |r: &mut util::Rng| {
        let subs: Vec<String> = (0..r.below(4)).map(|_| ["1", "12", "2", "a"][r.below(4)].to_string()).collect();
        format!("{}{}({})", ["", "^"][r.below(2)], ["A", "AB"][r.below(2)], subs.join(","))
    };
    let (l, mut plain) = (Locks::default(), Vec::<(LockName, u32)>::new());
    for _ in 0..100_000 {
        let (job, x) = (1 + r.below(3) as u32, n(&name(&mut r)));
        if r.below(3) > 0 {
            let clash = plain.iter().any(|(h, j)| *j != job && (h.global, &h.name) == (x.global, &x.name)
                && (h.key.starts_with(&x.key) || x.key.starts_with(&h.key)));
            assert_eq!(l.acquire(job, &[x.clone()], NOW), !clash);
            if !clash { plain.push((x, job)) }
        } else {
            l.release(job, &[x.clone()]);
            if let Some(i) = plain.iter().position(|p| *p == (x.clone(), job)) { plain.remove(i); }
        }
        if r.below(50) == 0 { l.release_all(job); plain.retain(|p| p.1 != job) }
    }
    assert_eq!(l.list().iter().map(|x| x.2 as usize).sum::<usize>(), plain.len());
}

#[test]
fn all_or_nothing_and_timeouts() {
    let l = Locks::default();
    l.acquire(1, &ns(&["^B"]), None);
    l.acquire(2, &ns(&["^X"]), None);
    assert!(!l.acquire(2, &ns(&["^A", "^B"]), NOW));
    is(&l, 2, &[("^X", 1)]);
    let t = Instant::now();
    assert!(!l.acquire(2, &ns(&["^A", "^B"]), Some(Duration::from_millis(80))));
    assert!(t.elapsed() >= Duration::from_millis(80));
    is(&l, 2, &[("^X", 1)]);
    scope(|s| {
        s.spawn(|| { assert!(l.acquire(2, &ns(&["^A", "^B"]), None)); });
        wait_until(|| l.waiting() == 1);
        // The waiter holds no part of its list yet.
        assert!(l.acquire(3, &ns(&["^A"]), NOW));
        l.release_all(1);
        sleep(Duration::from_millis(30));
        is(&l, 2, &[("^X", 1)]);
        l.release_all(3);
    });
    is(&l, 2, &[("^B", 1), ("^A", 1), ("^X", 1)]);
}

#[test]
fn waiters_go_in_order_and_before_the_owner() {
    let l = Locks::default();
    let (tx, rx) = channel();
    l.acquire(1, &ns(&["^A"]), None);
    scope(|s| {
        for j in 2..6u32 {
            let (tx, l) = (tx.clone(), &l);
            s.spawn(move || {
                assert!(l.acquire(j, &ns(&["^A(1)"]), Some(Duration::from_secs(20))));
                tx.send(j).unwrap();
                l.release_all(j);
            });
            wait_until(|| l.waiting() == j as usize - 1);
        }
        // Without this, a job that gets nothing would leave the last line waiting for ever.
        drop(tx);
        // LOCK ^A without a plus.
        l.release_all(1);
        assert!(l.acquire(1, &ns(&["^A"]), None));
        assert_eq!(rx.iter().take(4).collect::<Vec<_>>(), [2, 3, 4, 5]);
    });
}

#[test]
fn deadlock_lasts_until_someone_gives_up() {
    let l = Locks::default();
    l.acquire(1, &ns(&["^A"]), None);
    l.acquire(2, &ns(&["^B"]), None);
    scope(|s| {
        let forever = s.spawn(|| l.acquire(1, &ns(&["^B"]), None));
        assert!(!l.acquire(2, &ns(&["^A"]), Some(Duration::from_millis(100))));
        assert!(!forever.is_finished());
        l.release_all(2);
        assert!(forever.join().unwrap());
    });
}

/// The recipe in lock.rs for TROLLBACK.
#[test]
fn rollback_recipe() {
    let l = Locks::default();
    l.acquire(1, &ns(&["^A"]), None);
    let before = held(&l, 1);
    for x in ["^A", "^B", "^A"] { l.acquire(1, &ns(&[x]), None); }
    let grown = held(&l, 1).into_iter().flat_map(|(k, c)| {
        let had = before.iter().find(|b| b.0 == k).map_or(0, |b| b.1);
        vec![k; (c - had) as usize]
    });
    l.release(1, &grown.collect::<Vec<_>>());
    is(&l, 1, &[("^A", 1)]);
}

/// Only one job at a time inside, whatever the names.
#[test]
fn exclusion_under_load() {
    let l = Locks::default();
    let inside = std::sync::atomic::AtomicU32::new(0);
    scope(|s| for j in 1..=6u32 {
        let (l, inside) = (&l, &inside);
        s.spawn(move || for i in 0..2000 {
            let x = [["^A", "^B"], ["^B(1)", "^A(2,1)"], ["^A(2)", "^C"]][(i + j as usize) % 3];
            assert!(l.acquire(j, &ns(&x), None));
            assert_eq!(inside.fetch_add(1, std::sync::atomic::Ordering::SeqCst), 0);
            inside.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
            if i % 2 == 0 { l.release_all(j) } else { l.release(j, &ns(&x)) }
        });
    });
    wait_until(|| l.list().is_empty());
}
