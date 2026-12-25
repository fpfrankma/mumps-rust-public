//! Walks through a global that is changed on the way. Keys are read ahead there (src/ahead.rs), and none may be served that is
//! no longer there, or left out that has come. Every answer is compared with the plain model in util/model.rs.
mod util;
use m_store::{DiskStore, Options, Store, StoreErr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, Instant};
use util::model::{real, Model, Op, Out};
use util::{one_sub, Rng};

type Node = (Vec<u8>, Vec<Vec<u8>>);
fn n(i: usize) -> Vec<u8> { format!("{i:03}").into_bytes() }
fn at(i: usize) -> Node { (b"G".to_vec(), vec![n(i)]) }
fn under(i: usize, j: usize) -> Node { (b"G".to_vec(), vec![n(i), n(j)]) }
fn set(k: Node) -> Op { Op::Set(k, b"v".to_vec()) }

/// The store and the model side by side.
struct Both { s: Option<DiskStore>, m: Model, dir: PathBuf }
impl Drop for Both {
    fn drop(&mut self) {
        self.s = None;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
fn open(dir: &Path) -> DiskStore { DiskStore::open_split(dir, Options { move_at: 20_000, ..Options::default() }, Some(one_sub)).unwrap() }
impl Both {
    /// `nodes` are in the database file, where keys are read ahead.
    fn new(name: &str, nodes: impl Iterator<Item = Node>) -> Both {
        let dir = std::env::temp_dir().join(format!("m-store-ahead-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut b = Both { s: Some(open(&dir)), m: Model::default(), dir };
        for k in nodes { b.run(1, set(k)); }
        b.s = None;
        b.s = Some(open(&b.dir));
        b
    }
    fn store(&self) -> &DiskStore { self.s.as_ref().unwrap() }
    fn run(&mut self, job: u32, op: Op) -> Out {
        let out = real(self.store(), job, &op).unwrap();
        assert_eq!(out, self.m.run(&op), "job {job}: {op:?}");
        out
    }
    /// One step of a walk along the first subscripts.
    fn step(&mut self, from: &mut Vec<u8>, back: bool) -> bool {
        match self.run(1, Op::Order((b"G".to_vec(), vec![]), from.clone(), back)) {
            Out::Val(Some(k)) => { *from = k; true }
            _ => false,
        }
    }
    /// Walks through it all; `change` may do something after each step, and is told which one was found.
    fn walk(&mut self, back: bool, mut change: impl FnMut(&mut Both, usize)) -> usize {
        let (mut from, mut steps) = (vec![], 0);
        while self.step(&mut from, back) {
            steps += 1;
            change(self, std::str::from_utf8(&from).unwrap().parse().unwrap());
        }
        steps
    }
    /// Until everything written so far is in the database file.
    fn moved(&mut self) {
        let logs = |d: &Path| -> Vec<_> { std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name()).filter(|f| f.to_str().unwrap().starts_with("log.")).collect() };
        let (before, t) = (logs(&self.dir), Instant::now());
        for i in 0.. {
            self.run(1, Op::Set((b"FILL".to_vec(), vec![]), vec![b'x'; 500 + i % 2]));
            let now = logs(&self.dir);
            if now.len() == 1 && before.iter().all(|f| !now.contains(f)) { break }
            assert!(t.elapsed() < Duration::from_secs(60), "nothing is moved");
        }
    }
}

/// The places relative to the node just found that matter to keys read ahead: itself, the next ones, and the last ones of a
/// batch of 4, 8, 16, 32 and 64.
const PLACES: [usize; 13] = [0, 1, 2, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64];
fn ahead(i: usize, by: usize, back: bool) -> usize { if back { i.saturating_sub(by) } else { i + by } }

#[test]
fn nodes_killed_on_the_way() {
    for back in [false, true] {
        for job in [1, 2] {
            for place in PLACES {
                let mut b = Both::new(&format!("kill{back}{job}{place}"), (0..260).map(at));
                b.walk(back, |b, i| if i % 9 == 0 { b.run(job, Op::Kill(at(ahead(i, place, back)))); });
            }
        }
    }
}

#[test]
fn nodes_that_come_on_the_way() {
    for back in [false, true] {
        for job in [1, 2] {
            for place in PLACES {
                // Only the even ones are there at first.
                let mut b = Both::new(&format!("come{back}{job}{place}"), (0..260).step_by(2).map(at));
                b.walk(back, |b, i| if i % 10 == 0 { b.run(job, set(at(ahead(i, place | 1, back)))); });
            }
        }
    }
}

/// `F  S I=$O(^G("")) Q:I=""  K ^G(I)`, and the same with the loop variable kept.
#[test]
fn a_queue_that_is_emptied() {
    for back in [false, true] {
        for keep in [false, true] {
            let mut b = Both::new(&format!("queue{back}{keep}"), (0..300).map(at));
            let (mut from, mut found) = (vec![], 0);
            while b.step(&mut from, back) {
                found += 1;
                b.run(1, Op::Kill((b"G".to_vec(), vec![from.clone()])));
                if found % 50 == 0 { b.run(2, set(at(500 + found))); }
                if !keep { from.clear() }
            }
            assert!(found >= 300);
            assert_eq!(b.run(1, Op::Data((b"G".to_vec(), vec![]))), Out::Data(if keep && back { 10 } else { 0 }));
        }
    }
}

#[test]
fn inside_transactions() {
    for back in [false, true] {
        let mut b = Both::new(&format!("tx{back}"), (0..300).map(at));
        let mut turn = 0;
        b.walk(back, |b, i| {
            turn += 1;
            match turn % 12 {
                1 => { b.run(1, Op::Start); }
                2 => { b.run(1, Op::Kill(at(ahead(i, 1, back)))); }
                3 => { b.run(1, Op::Start); b.run(1, Op::Kill(at(ahead(i, 2, back)))); b.run(1, set(under(ahead(i, 1, back), 5))); }
                5 => { b.run(1, Op::Rollback(1)); }
                6 => { b.run(1, Op::Start); b.run(1, Op::Kill(at(ahead(i, 3, back)))); }
                7 => { b.run(1, Op::Commit); }
                9 => { b.run(1, if turn % 24 == 9 { Op::Commit } else { Op::Rollback(0) }); }
                _ => {}
            }
        });
        while !b.m.saved.is_empty() { b.run(1, Op::Commit); }
        b.walk(back, |_, _| {});
    }
}

/// Only what the program was told counts as read: a commit further on does not disturb the transaction, one before it does.
#[test]
fn what_a_transaction_has_read() {
    for back in [false, true] {
        let b = Both::new(&format!("read{back}"), (0..300).map(at));
        let s = b.store();
        let walk = |steps: usize| {
            let mut k = vec![];
            for _ in 0..steps { k = s.order(1, b"G", b"", &k, back).unwrap().unwrap() }
        };
        let place = |i: usize| util::sub(std::str::from_utf8(&n(if back { 299 - i } else { i })).unwrap());
        for steps in [1, 2, 3, 5, 9, 20, 40, 100] {
            for (other, lost) in [(steps, false), (steps + 1, false), (steps + 30, false), (steps - 1, true), (0, true)] {
                s.t_start(1).unwrap();
                walk(steps);
                s.kill(2, b"G", &place(other)).unwrap();
                let r = s.t_commit(1);
                assert_eq!(r, if lost { Err(StoreErr::Restart) } else { Ok(()) }, "{steps} steps, then ${other} is killed, back {back}");
                s.t_rollback(1, 0).unwrap();
                s.set(2, b"G", &place(other), b"v").unwrap();
            }
        }
    }
}

/// The database file is replaced during the walk, with other nodes in it.
#[test]
fn another_database_file() {
    for back in [false, true] {
        let mut b = Both::new(&format!("file{back}"), (0..300).step_by(2).map(at));
        let mut turn = 0;
        b.walk(back, |b, i| {
            turn += 1;
            if turn % 40 == 25 {
                for by in [1, 5, 21] { b.run(2, set(at(ahead(i, by, back)))); }
                for by in [2, 6, 30] { b.run(2, Op::Kill(at(ahead(i, by, back)))); }
                b.moved();
            }
        });
        assert!(turn > 100);
    }
}

/// $ORDER does not go down: most keys read ahead here are of no use.
#[test]
fn large_and_small_subtrees() {
    for back in [false, true] {
        let nodes = (0..120).flat_map(|i| {
            let below = [0, 1, 200, 3, 70, 0, 9][i % 7];
            (0..below).map(move |j| under(i, j)).chain((below == 0 || i % 2 == 0).then(|| at(i)))
        });
        let mut b = Both::new(&format!("deep{back}"), nodes);
        assert_eq!(b.walk(back, |_, _| {}), 120);
        // A loop in a loop, and a look into another global.
        b.walk(back, |b, i| {
            let mut k = vec![];
            while let Out::Val(Some(next)) = b.run(1, Op::Order(at(i), k.clone(), back)) { k = next }
            b.run(1, Op::Order((b"FILL".to_vec(), vec![]), vec![], !back));
        });
        // All of it with $QUERY.
        let (mut k, mut count) = (if back { at(999) } else { (b"G".to_vec(), vec![]) }, 0);
        while let Out::Node(Some((next, _))) = b.run(1, Op::Query(k.clone(), back)) { k.1 = next; count += 1 }
        assert_eq!(count, b.m.now.keys().filter(|k| k.0 == b"G").count());
    }
}

/// Anything at any time, close to where the walk is.
#[test]
fn random_changes_on_the_way() {
    let rounds = std::env::var("AHEAD_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
    std::thread::scope(|t| for part in 0..4 {
        t.spawn(move || for round in 0..rounds {
            let seed = part * 1000 + round;
            let mut r = Rng::new(seed);
            let nodes: Vec<Node> = (0..400).filter(|_| r.below(3) > 0).map(at).collect();
            let more: Vec<Node> = (0..300).map(|_| under(r.below(400), r.below(100))).collect();
            let mut b = Both::new(&format!("any{seed}"), nodes.into_iter().chain(more));
            for _ in 0..12 {
                let (back, busy) = (r.below(2) == 1, [2, 6, 30, 200][r.below(4)]);
                b.walk(back, |b, i| {
                    if r.below(busy) > 0 { return }
                    let far = [3, 10, 70][r.below(3)];
                    let near = ahead(i, r.below(far), if r.below(5) == 0 { !back } else { back });
                    // Another job would disturb the transaction, which the model cannot show.
                    let job = if b.m.saved.is_empty() { 1 + r.below(2) as u32 } else { 1 };
                    match r.below(20) {
                        0..=5 => { b.run(job, Op::Kill(at(near))); }
                        6 => { b.run(job, Op::KillNode(at(near))); }
                        7..=11 => { b.run(job, set(at(near))); }
                        12 => { b.run(job, set(under(near, r.below(100)))); }
                        13 => { b.run(1, Op::Order((b"G".to_vec(), vec![]), n(near), r.below(2) == 1)); }
                        14 => { b.run(1, Op::Query(at(near), r.below(2) == 1)); }
                        15 | 16 if b.m.saved.len() < 3 => { b.run(1, Op::Start); }
                        17 if !b.m.saved.is_empty() => { b.run(1, Op::Commit); }
                        18 if !b.m.saved.is_empty() => { let l = r.below(b.m.saved.len()) as u32; b.run(1, Op::Rollback(l)); }
                        19 if b.m.saved.is_empty() && r.below(4) == 0 => b.moved(),
                        _ => {}
                    }
                });
                while !b.m.saved.is_empty() { b.run(1, Op::Commit); }
            }
        });
    });
}

/// Several threads walk while others write right beside and below, and the database file is replaced again and again.
/// Which nodes there are on the way is known, so every key can be checked.
#[test]
fn many_at_once() {
    let mut b = Both::new("many", (0..300).map(at).chain((0..300).map(|i| under(i, 500))));
    b.moved();
    let (s, dir) = (b.store(), &b.dir);
    let (end, steps) = (Instant::now() + Duration::from_secs(5), AtomicUsize::new(0));
    let (going, low, high) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    let mut files = std::collections::BTreeSet::new();
    std::thread::scope(|t| {
        for job in 0..6 {
            let steps = &steps;
            t.spawn(move || {
                let mut turn = job as usize;
                while Instant::now() < end {
                    let back = turn % 2 == 1;
                    // Now and then a second walk inside the first one, as programs do.
                    let (mut from, mut inner) = (vec![], vec![]);
                    for i in 0..300 {
                        let want = n(if back { 299 - i } else { i });
                        let got = real(s, 10 + job, &Op::Order((b"G".to_vec(), vec![]), from, back)).unwrap();
                        assert_eq!(got, Out::Val(Some(want.clone())), "job {job}, step {i}, back {back}");
                        if turn % 3 == 0 {
                            let got = real(s, 10 + job, &Op::Order((b"G".to_vec(), vec![want.clone()]), if back { b"501".to_vec() } else { b"499".to_vec() }, back)).unwrap();
                            assert_eq!(got, Out::Val(Some(n(500))), "job {job}, below {i}, back {back}");
                            let got = real(s, 10 + job, &Op::Order((b"H".to_vec(), vec![]), inner, false)).unwrap();
                            inner = match got { Out::Val(Some(k)) => k, _ => vec![] };
                        }
                        from = want;
                    }
                    let got = real(s, 10 + job, &Op::Order((b"G".to_vec(), vec![]), from, back)).unwrap();
                    assert_eq!(got, Out::Val(None), "job {job}, at the end, back {back}");
                    steps.fetch_add(301, SeqCst);
                    turn += 1;
                }
            });
        }
        // A queue: one thread adds behind and takes away in front. Everything below `low` is gone, everything from `going` to
        // `high` is there, and the one between may be either.
        let (going, low, high) = (&going, &low, &high);
        let name = |i: usize| format!("{i:09}").into_bytes();
        t.spawn(move || {
            while Instant::now() < end {
                let h = high.load(SeqCst);
                real(s, 30, &Op::Set((b"Q".to_vec(), vec![name(h)]), vec![b'q'; 60])).unwrap();
                high.store(h + 1, SeqCst);
                let l = low.load(SeqCst);
                if h - l > 300 {
                    going.store(l + 1, SeqCst);
                    real(s, 30, &Op::Kill((b"Q".to_vec(), vec![name(l)]))).unwrap();
                    low.store(l + 1, SeqCst);
                }
            }
        });
        for job in 0..3 {
            t.spawn(move || {
                let mut last: Option<usize> = None;
                while Instant::now() < end {
                    let (l, h) = (low.load(SeqCst), high.load(SeqCst));
                    let got = real(s, 40 + job, &Op::Order((b"Q".to_vec(), vec![]), last.map_or(vec![], name), false)).unwrap();
                    let gone = going.load(SeqCst);
                    let first = last.map_or(0, |i| i + 1).max(l);
                    let got = match got { Out::Val(Some(k)) => Some(std::str::from_utf8(&k).unwrap().parse::<usize>().unwrap()), _ => None };
                    match got {
                        // Nothing that was gone before the question, and nothing left out that is still there after it.
                        Some(k) => assert!(k >= first && (k == first || gone > first || first >= h), "after {last:?} came {k}; {l} to {h} were there, {gone} is the first now"),
                        None => assert!(first >= h || gone > first, "nothing after {last:?}; {l} to {h} were there, {gone} is the first now"),
                    }
                    last = got;
                }
            });
        }
        for job in 0..3u32 {
            t.spawn(move || {
                let mut r = Rng::new(77 + job as u64);
                while Instant::now() < end {
                    let (i, j) = (r.below(300), 100 * (job as usize + 1) + r.below(90));
                    let k = match r.below(4) {
                        0 => ([b"F".to_vec(), b"H".to_vec()][r.below(2)].clone(), vec![n(i)]),
                        // Below the nodes of the walk, never beside node 500: 499 and 501 stay free.
                        _ => under(i, j),
                    };
                    let op = if r.below(3) == 0 { Op::Kill(k) } else { Op::Set(k, vec![b'v'; 40 + r.below(200)]) };
                    real(s, 20 + job, &op).unwrap();
                }
            });
        }
        while Instant::now() < end {
            files.extend(std::fs::read_dir(dir).unwrap().filter_map(|e| Some(e.ok()?.file_name())).filter(|f| f.to_str().unwrap().starts_with("log.")));
            std::thread::sleep(Duration::from_millis(5));
        }
    });
    let steps = steps.into_inner();
    println!("{steps} steps while the file was replaced {} times; {} went through the queue", files.len(), low.into_inner());
    assert!(files.len() > 10 && steps > 5_000, "{steps} steps, {} files: too little to say anything", files.len());
}
