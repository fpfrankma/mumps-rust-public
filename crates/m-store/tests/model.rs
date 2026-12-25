//! Random operations compared with the plain model in util/model.rs.
//! MODEL_OPS sets the number of operations per seed and store, SEED the first seed.
mod util;
use m_store::engine::position;
use m_store::{DiskStore, MemStore, Options, Store, StoreErr};
use util::model::{random_op, real, Model, Op, Out};
use util::{one_sub, Rng};

fn var(name: &str, default: u64) -> u64 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default) }
fn mem() -> MemStore { MemStore::new().with_split(one_sub) }
fn disk(dir: &std::path::Path) -> DiskStore {
    DiskStore::open_split(dir, Options { sync: false, move_at: 30_000, cache: 4 << 20 }, Some(one_sub)).unwrap()
}
fn folder(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("m-store-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// Goes on from the last $ORDER or $QUERY, so that there are walks with other operations between their steps.
fn go_on(walk: &Option<Op>, other: Op) -> Op { walk.clone().unwrap_or(other) }
/// The next step after `op`, which gave `out`; the same walk if it was none.
fn on_from(walk: Option<Op>, op: &Op, out: &Out) -> Option<Op> {
    match (op, out) {
        (Op::Order(top, _, back), Out::Val(v)) => v.as_ref().map(|v| Op::Order(top.clone(), v.clone(), *back)),
        (Op::Query(top, back), Out::Node(v)) => v.as_ref().map(|v| Op::Query((top.0.clone(), v.0.clone()), *back)),
        _ => walk,
    }
}

/// One job, transactions included. `again` may close and reopen the store between transactions.
fn single<S: Store>(seed: u64, n: u64, mut s: S, again: impl Fn(S) -> S) {
    let (mut r, mut m, mut walk) = (Rng::new(seed), Model::default(), None);
    for i in 0..n {
        let op = match r.below(40) {
            0 if m.saved.len() < 5 => Op::Start,
            1 | 2 if !m.saved.is_empty() => Op::Commit,
            3 if !m.saved.is_empty() && r.below(3) == 0 => Op::Rollback(r.below(m.saved.len() + 1) as u32),
            4..=15 => go_on(&walk, random_op(&mut r, 7)),
            _ => random_op(&mut r, 7),
        };
        let out = m.run(&op);
        walk = on_from(walk, &op, &out);
        assert_eq!(real(&s, 1, &op), Ok(out), "seed {seed}, step {i}: {op:?}\n{m:?}");
        if m.saved.is_empty() && r.below(4000) == 0 { s = again(s) }
    }
}

#[test]
fn one_job_in_memory() {
    std::thread::scope(|t| for seed in 0..4 { t.spawn(move || single(var("SEED", 1) + seed, var("MODEL_OPS", 50_000), mem(), |s| s)); });
}
#[test]
fn one_job_on_disk() {
    std::thread::scope(|t| for seed in 0..4 {
        t.spawn(move || {
            let d = folder(&format!("one{seed}"));
            single(var("SEED", 1) + seed, var("MODEL_OPS", 50_000), disk(&d), |s| { drop(s); disk(&d) });
            std::fs::remove_dir_all(&d).unwrap();
        });
    });
}

#[derive(Debug)]
#[allow(dead_code)] // `job` is for messages
struct Event { at: u64, wrote: bool, committed: bool, job: u32, ops: Vec<(Op, Out)> }

/// One job's part: single operations, and transactions with inner levels that are tried again until they commit.
fn job<S: Store>(s: &S, job: u32, seed: u64, n: u64) -> (Vec<Event>, u64) {
    let (mut r, mut log, mut done, mut restarts, mut walk) = (Rng::new(seed * 1000 + job as u64), vec![], 0, 0, None);
    while done < n {
        if r.below(3) == 0 {
            let other = random_op(&mut r, 3);
            let op = if r.below(2) == 0 { go_on(&walk, other) } else { other };
            let out = real(s, job, &op).unwrap();
            walk = on_from(walk, &op, &out);
            let (at, wrote) = position();
            log.push(Event { at, wrote, committed: true, job, ops: vec![(op, out)] });
            done += 1;
            continue;
        }
        let mut plan = vec![Op::Start];
        let mut level = 1;
        for _ in 0..2 + r.below(8) {
            plan.push(match r.below(12) {
                0 if level < 3 => { level += 1; Op::Start }
                1 if level > 1 => { level -= 1; Op::Commit }
                2 if level > 1 => { level = 1 + r.below(level as usize - 1) as u32; Op::Rollback(level) }
                _ => random_op(&mut r, 3),
            });
        }
        plan.extend((0..level).map(|_| Op::Commit));
        if r.below(20) == 0 { *plan.last_mut().unwrap() = Op::Rollback(0) }
        loop {
            let (mut ops, mut at, mut lost) = (vec![], (0, false), false);
            for op in &plan {
                if r.below(6) == 0 { std::thread::yield_now() }
                let op = &if matches!(op, Op::Order(..) | Op::Query(..)) { go_on(&walk, op.clone()) } else { op.clone() };
                match real(s, job, op) {
                    Ok(out) => {
                        walk = on_from(walk, op, &out);
                        ops.push((op.clone(), out))
                    }
                    Err(StoreErr::Restart) => { lost = true; break }
                    Err(e) => panic!("{e:?}"),
                }
                if !matches!(op, Op::Start | Op::Set(..) | Op::Kill(_) | Op::KillNode(_) | Op::Rollback(_)) { at = position() }
            }
            done += ops.len() as u64;
            let committed = !lost && matches!(plan.last(), Some(Op::Commit));
            let reads = ops.iter().any(|(_, o)| !matches!(o, Out::Done | Out::Level(_)));
            // An attempt that read nothing has no place of its own; without a commit it does not matter either.
            if committed || reads { log.push(Event { at: at.0, wrote: at.1 && committed, committed, job, ops }) }
            if !lost { break }
            restarts += 1;
        }
    }
    (log, restarts)
}

/// Replays everything in the order of commits. Each operation must give what it gave then, also in attempts that lost.
fn serial(mut log: Vec<Event>) -> Model {
    log.sort_by_key(|e| (e.at, !e.wrote));
    let (mut m, mut commits) = (Model::default(), 0);
    for e in &log {
        if e.wrote {
            commits += 1;
            assert_eq!(e.at, commits, "two commits in one place, or one missing");
        }
        let before = m.now.clone();
        for (op, out) in &e.ops { assert_eq!(&m.run(op), out, "{op:?} in {e:?}\nstate before: {before:?}") }
        m.saved.clear();
        if e.committed { assert!(e.wrote || m.now == before, "a change that was not counted: {e:?}") } else { m.now = before }
    }
    m
}

fn several<S: Store>(seed: u64, n: u64, s: &S) {
    const JOBS: u32 = 6;
    let parts: Vec<_> = std::thread::scope(|t| {
        let h: Vec<_> = (1..=JOBS).map(|j| t.spawn(move || job(s, j, seed, n / JOBS as u64))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let restarts: u64 = parts.iter().map(|p| p.1).sum();
    let log: Vec<Event> = parts.into_iter().flat_map(|p| p.0).collect();
    let (ops, events) = (log.iter().map(|e| e.ops.len()).sum::<usize>(), log.len());
    let m = serial(log);
    println!("seed {seed}: {ops} operations in {events} steps, {restarts} restarts");
    assert!(restarts > n / 1000, "too few conflicts to prove anything");
    // What is left must be the model's last state.
    let (mut left, mut name) = (0, vec![]);
    while let Some(n) = s.order_name(9, &name, false).unwrap() {
        let mut k = vec![];
        left += s.get(9, &n, &k).unwrap().is_some() as usize;
        while let Some((next, _)) = s.query(9, &n, &k, false).unwrap() { left += 1; k = next }
        name = n;
    }
    assert_eq!(left, m.now.len());
    for (k, v) in &m.now { assert_eq!(real(s, 9, &Op::Get(k.clone())), Ok(Out::Val(Some(v.clone())))) }
}

#[test]
fn several_jobs_in_memory() { for i in 0..2 { several(var("SEED", 1) + i, var("MODEL_OPS", 50_000), &mem()) } }
#[test]
fn several_jobs_on_disk() {
    for i in 0..2 {
        let d = folder(&format!("several{i}"));
        several(var("SEED", 1) + i, var("MODEL_OPS", 50_000), &disk(&d));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
