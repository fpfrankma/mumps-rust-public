//! Kills a process that is writing to the store, again and again, and looks at what is left.
//!
//! Tested promise: when the *process* is killed (TerminateProcess, SIGKILL), every commit it has reported is there and
//! every transaction is whole. A power cut is another matter and is not tested here.
//!   KILL_ROUNDS=200 KILL_FROM=1 [KILL_PAUSE=5000] cargo test -p m-store --test kill -- --nocapture
mod util;
use m_store::{DiskStore, Options, Store, StoreErr};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use util::{key, one_sub, Rng};

const JOBS: u32 = 3;
const KEEP: u64 = 20;
type Dump = BTreeMap<(Vec<u8>, Vec<u8>), Vec<u8>>;

fn open(d: &Path) -> DiskStore {
    // A small log, so that many kills fall into a move to the database file.
    DiskStore::open_split(d, Options { move_at: 20_000, cache: 4 << 20, ..Options::default() }, Some(one_sub)).unwrap()
}
fn num(v: Option<Vec<u8>>) -> u64 { v.map_or(0, |v| String::from_utf8(v).unwrap().parse().unwrap()) }
fn text(job: u32, i: u64) -> Vec<u8> { format!("{job}/{i};").repeat(1 + (i * 7 % 150) as usize).into_bytes() }
fn k(a: impl ToString, b: impl ToString) -> Vec<u8> { key(&[&a.to_string(), &b.to_string()]) }

/// Transaction `i` of a job. Job and number decide everything in it but the shared total.
fn transaction(s: &DiskStore, j: u32, i: u64) -> Result<(), StoreErr> {
    let n = i.to_string().into_bytes();
    s.t_start(j)?;
    s.set(j, b"L", &k(j, 0), &n)?;
    s.set(j, b"A", &k(j, i), &text(j, i))?;
    if i > KEEP { s.kill(j, b"A", &k(j, i - KEEP))? }
    s.set(j, b"B", &k(i % 7, j), &n)?;
    s.kill(j, b"D", &key(&[&j.to_string()]))?;
    for x in 0..3 { s.set(j, b"D", &k(j, i + x), &n)? }
    s.update(j, b"T", b"", &mut |o| (num(o.map(|o| o.to_vec())) + 1).to_string().into_bytes())?;
    s.t_commit(j)
}

/// The process that gets killed. It says "@job n" when transaction n is committed, "@job n s" after a single SET.
#[test]
#[ignore]
fn child() {
    let Ok(dir) = std::env::var("KILL_DIR") else { return };
    let say = |t: String| std::io::stdout().write_all(t.as_bytes()).unwrap();
    // Makes the moment between a transaction and the single SET longer, so that more kills fall into it.
    let pause: u64 = std::env::var("KILL_PAUSE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let s = &open(Path::new(&dir));
    say("@open\n".into());
    std::thread::scope(|t| for j in 1..=JOBS {
        t.spawn(move || {
            let mut i = num(s.get(j, b"L", &k(j, 0)).unwrap());
            loop {
                i += 1;
                while let Err(e) = transaction(s, j, i) { assert_eq!(e, StoreErr::Restart) }
                say(format!("@{j} {i}\n"));
                if i % 5 == 0 {
                    if pause > 0 { std::thread::sleep(Duration::from_micros(i * 7919 % pause)) }
                    s.set(j, b"S", &k(j, 0), i.to_string().as_bytes()).unwrap();
                    say(format!("@{j} {i} s\n"));
                }
            }
        });
    });
}

fn dump(s: &DiskStore) -> Dump {
    let (mut all, mut name) = (Dump::new(), vec![]);
    while let Some(n) = s.order_name(9, &name, false).unwrap() {
        let mut key = vec![];
        if let Some(v) = s.get(9, &n, &key).unwrap() { all.insert((n.clone(), key.clone()), v); }
        while let Some((next, v)) = s.query(9, &n, &key, false).unwrap() { all.insert((n.clone(), next.clone()), v); key = next }
        name = n;
    }
    all
}

/// What has been reported: transactions and single sets, by job.
#[derive(Default, Clone, Debug)]
struct Said { last: [u64; JOBS as usize], single: [u64; JOBS as usize] }

/// The single SET follows every fifth transaction. A process killed between the two never makes up for it: the next one goes
/// on with the transaction after. So a gap can grow with each such kill, but only by that one SET.
/// `n0`, `s0`: transaction and single SET found at the last check; `kills` since then.
fn single_is_right(n0: u64, s0: u64, kills: u64, n: u64, single: u64) -> bool {
    let newest = n - n % 5;
    if kills > 1 {
        // Where the processes in between started is not known.
        return single % 5 == 0 && single >= s0 && single <= newest && (newest - single) / 5 <= (n0 - n0 % 5 - s0) / 5 + kills;
    }
    if newest <= n0 { return single == s0 }
    single == newest || single == if newest - 5 > n0 { newest - 5 } else { s0 }
}

/// Everything in the store must be what the last transaction of each job says it is, to the last node.
/// `start` is what the last check found, `said` what has been reported up to now.
fn check(s: &DiskStore, start: &Said, said: &Said, skipped: u64, gaps: &mut [u64; 2], what: &str) -> Said {
    let (found, mut want, mut now) = (dump(s), Dump::new(), Said::default());
    let mut put = |n: &[u8], k: Vec<u8>, v: Vec<u8>| { want.insert((n.to_vec(), k), v); };
    for j in 1..=JOBS {
        let x = j as usize - 1;
        let n = num(found.get(&(b"L".to_vec(), k(j, 0))).cloned());
        // Killed between commit and report, a job has at most one commit it did not report, for each kill.
        assert!(n >= said.last[x] && n <= said.last[x] + 1 + skipped, "{what}: job {j} reported {}, found {n}", said.last[x]);
        let single = num(found.get(&(b"S".to_vec(), k(j, 0))).cloned());
        assert!(single >= said.single[x], "{what}: job {j} reported single set {}, found {single}", said.single[x]);
        assert!(single_is_right(start.last[x], start.single[x], skipped + 1, n, single),
            "{what}: job {j}, single set {single} at transaction {n}; before {skipped}+1 kills {} at {}", start.single[x], start.last[x]);
        gaps[0] += (n - n % 5 > single) as u64;
        gaps[1] += (n - n % 5 > single + 5) as u64;
        (now.last[x], now.single[x]) = (n, single);
        if single > 0 { put(b"S", k(j, 0), single.to_string().into_bytes()) }
        if n == 0 { continue }
        let t = n.to_string().into_bytes();
        put(b"L", k(j, 0), t.clone());
        for i in n.saturating_sub(KEEP - 1).max(1)..=n { put(b"A", k(j, i), text(j, i)) }
        for i in n.saturating_sub(6).max(1)..=n { put(b"B", k(i % 7, j), i.to_string().into_bytes()) }
        for i in 0..3 { put(b"D", k(j, n + i), t.clone()) }
    }
    let total: u64 = now.last.iter().sum();
    if total > 0 { put(b"T", vec![], total.to_string().into_bytes()) }
    assert!(found == want, "{what}: not what {now:?} should have left; differing keys: {:?}",
        found.iter().filter(|(k, v)| want.get(*k) != Some(v)).map(|x| x.0).chain(want.keys().filter(|k| !found.contains_key(*k))).collect::<Vec<_>>());
    now
}

/// A process that dies while it makes a new database must not leave something that can never be opened again.
#[test]
fn killed_while_making_the_database() {
    let rounds = std::env::var("KILL_NEW").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let root = std::env::temp_dir().join(format!("m-store-new-{}", std::process::id()));
    let (mut r, mut unmade, mut half) = (Rng::new(rounds), 0, 0);
    for round in 0..rounds {
        let dir = root.join(round.to_string());
        let mut c = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child", "--ignored", "--nocapture", "--test-threads=1"])
            .env("KILL_DIR", &dir).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        // The folder comes first, the database right after it.
        while !dir.exists() { std::thread::yield_now() }
        std::thread::sleep(Duration::from_micros(r.below(8_000) as u64));
        c.kill().unwrap();
        c.wait().unwrap();
        let files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        unmade += files.is_empty() as u64;
        half += (!files.is_empty() && !files.iter().any(|f| f.starts_with("log."))) as u64;
        match DiskStore::open(&dir) {
            Ok(s) => s.set(1, b"A", b"", b"x").unwrap(),
            Err(e) => panic!("round {round}: cannot be opened any more: {e:?}, files {files:?}"),
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    println!("{rounds} new databases, killed before the file in {unmade}, before the first log in {half}");
}

#[test]
fn killed_at_any_moment() {
    let var = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (rounds, from) = (var("KILL_ROUNDS", 15), var("KILL_FROM", 1));
    let root = std::env::temp_dir().join(format!("m-store-kill-{}", std::process::id()));
    let (mut start, mut said, mut skipped, mut dir) = (Said::default(), Said::default(), 0, root.join("none"));
    let (mut commits, mut early, mut moving, mut unread, mut aimed, mut gaps) = (0, 0, 0, 0, 0, [0; 2]);
    let t = Instant::now();
    for round in from..from + rounds {
        let mut r = Rng::new(round);
        if round == from || round % 25 == 0 {
            let _ = std::fs::remove_dir_all(&root);
            dir = root.join(round.to_string());
            (start, said, skipped) = (Said::default(), Said::default(), 0);
        }
        let mut c = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child", "--ignored", "--nocapture", "--test-threads=1"])
            .env("KILL_DIR", &dir).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let mut out = BufReader::new(c.stdout.take().unwrap()).lines();
        // One in four dies early, often while it opens or recovers the store.
        // Another one dies when a fifth transaction is reported: between its commit and the single SET, or close to it.
        let how = r.below(4);
        let is_early = how == 0;
        let mut read = vec![];
        if !is_early { while !out.next().expect("the child ended by itself").unwrap().contains("@open") {} }
        if how == 1 {
            aimed += 1;
            loop {
                let l = out.next().expect("the child ended by itself").unwrap();
                let fifth = l.split_once(' ').and_then(|(_, n)| n.parse::<u64>().ok()).is_some_and(|n| n % 5 == 0);
                read.push(l);
                if fifth { break }
            }
        } else {
            std::thread::sleep(Duration::from_micros(r.below(if is_early { 40_000 } else { 60_000 }) as u64));
        }
        c.kill().unwrap();
        c.wait().unwrap();
        let before = said.last;
        let mut opened = !is_early;
        for line in read.into_iter().chain(out.map_while(Result::ok)) {
            // The test harness writes its own text before our first line.
            let Some((_, l)) = line.split_once('@') else { continue };
            let p: Vec<&str> = l.split(' ').collect();
            if p[0] == "open" { opened = true; continue }
            let (j, n): (usize, u64) = (p[0].parse().unwrap(), p[1].parse().unwrap());
            if p.len() == 3 { said.single[j - 1] = n } else { said.last[j - 1] = n }
        }
        let mut err = String::new();
        std::io::Read::read_to_string(&mut c.stderr.take().unwrap(), &mut err).unwrap();
        assert!(!err.contains("panicked"), "round {round}: {err}");
        early += !opened as u64;
        commits += said.last.iter().zip(before).map(|(a, b)| a.saturating_sub(b)).sum::<u64>();
        moving += (std::fs::read_dir(&dir).map_or(0, |d| d.filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with("log.")).count()) > 1) as u64;
        // Sometimes the next process finds the store as it was left, not tidied up by us.
        if r.below(3) == 0 && round + 1 < from + rounds && (round + 1) % 25 != 0 { skipped += 1; unread += 1; continue }
        start = check(&open(&dir), &start, &said, skipped, &mut gaps, &format!("round {round}"));
        (said, skipped) = (start.clone(), 0);
    }
    let _ = std::fs::remove_dir_all(&root);
    println!("rounds {from} to {}: {commits} reported transactions, all there and whole; {early} killed before the store was open, \
        {moving} with a move to the file under way, {unread} checked only after the next kill, {aimed} aimed at the moment after a commit, single set \
        missing {} times, two or more in a row {} times; {:.0} s", from + rounds - 1, gaps[0], gaps[1], t.elapsed().as_secs_f64());
}
