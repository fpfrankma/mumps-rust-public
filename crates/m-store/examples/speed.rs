//! Speed of the finished stores through `trait Store`: cargo run --release --example speed -- <new folder> [nodes]
use m_store::{DiskStore, MemStore, Options, Store, StoreErr};
use std::time::Instant;

/// Fixed length, ended by a zero byte that occurs nowhere else.
fn sub(i: u64) -> Vec<u8> { format!("\x02{i:09}\x00").into_bytes() }
fn one_sub(k: &[u8]) -> usize { k.iter().position(|b| *b == 0).map_or(k.len(), |i| i + 1) }
fn mix(i: u64, n: u64) -> u64 { (i.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20) % n }
const VAL: &[u8] = b"PATIENT,NUMBER ONE^M^2450101^^^^^^123456789";

fn time(what: &str, jobs: u32, each: u64, f: impl Fn(u32, u64) + Sync) {
    let t = Instant::now();
    std::thread::scope(|s| for j in 1..=jobs { let f = &f; s.spawn(move || for i in 0..each { f(j, i) }); });
    let (n, s) = (each * jobs as u64, t.elapsed().as_secs_f64());
    println!("  {what:<44}{jobs:>3} jobs{:>11.0} /s{:>9.2} us per job", n as f64 / s, s * 1e6 / each as f64);
}

fn transaction(s: &dyn Store, j: u32, i: u64, name: &[u8]) -> Result<(), StoreErr> {
    s.t_start(j)?;
    let at = mix(i, 1000);
    for x in 0..2 { s.get(j, name, &sub(at + x))?; }
    for x in 0..5 { s.set(j, name, &sub(at + x), VAL)? }
    s.t_commit(j)
}

fn run(title: &str, s: &dyn Store, n: u64, sets: u64) {
    println!("{title}");
    time("set, new node, ascending", 1, sets, |j, i| s.set(j, b"DPT", &sub(i), VAL).unwrap());
    time("set, existing node, random", 1, sets, |j, i| s.set(j, b"DPT", &sub(mix(i, sets)), VAL).unwrap());
    if sets < n { return }
    time("get, random", 1, n, |j, i| assert!(s.get(j, b"DPT", &sub(mix(i, n))).unwrap().is_some()));
    time("order, random", 1, n, |j, i| { s.order(j, b"DPT", b"", &sub(mix(i, n)), false).unwrap(); });
    time("order, one after the other", 1, n, |j, i| { s.order(j, b"DPT", b"", &sub(i), false).unwrap(); });
    time("transaction of 2 gets and 5 sets", 1, n / 10, |j, i| transaction(s, j, i, b"T").unwrap());
    for jobs in [4, 8] {
        time("get, random", jobs, n / 4, |j, i| { s.get(j, b"DPT", &sub(mix(i + j as u64, n))).unwrap(); });
        time("set, own global", jobs, n / 8, |j, i| s.set(j, &[b'A' + j as u8], &sub(i), VAL).unwrap());
        time("transactions, own globals", jobs, n / 40, |j, i| transaction(s, j, i, &[b'A' + j as u8]).unwrap());
        time("transactions, one shared global", jobs, n / 40, |j, i| while transaction(s, j, i + j as u64 * 1000, b"T").is_err() {});
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, n) = (std::path::PathBuf::from(&a[1]), a.get(2).map_or(300_000, |n| n.parse().unwrap()));
    std::fs::create_dir(&dir).unwrap();
    run("in memory", &MemStore::new().with_split(one_sub), n, n);
    let open = |sync, name: &str| DiskStore::open_split(dir.join(name), Options { sync, ..Options::default() }, Some(one_sub)).unwrap();
    let s = open(false, "a");
    run("on disk", &s, n, n);
    let t = Instant::now();
    drop(s);
    println!("  close {:.2} s", t.elapsed().as_secs_f64());
    let t = Instant::now();
    let s = open(false, "a");
    println!("  open {:.3} s; now everything is in the database file", t.elapsed().as_secs_f64());
    for i in 0..n { s.get(1, b"DPT", &sub(i)).unwrap(); }
    time("get, random", 1, n, |j, i| assert!(s.get(j, b"DPT", &sub(mix(i, n))).unwrap().is_some()));
    time("order, one after the other", 1, n, |j, i| { s.order(j, b"DPT", b"", &sub(i), false).unwrap(); });
    drop(s);
    run("on disk, every commit synced", &open(true, "b"), n, 300);
}
