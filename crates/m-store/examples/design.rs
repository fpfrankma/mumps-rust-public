//! The comparison behind the choice of disk store (NOTES-m-store.md). Not part of the store.
//!   cargo run --release --example design -- <new folder> <nodes>
use m_store::engine::Log;
use m_store::log::LogFile;
use m_store::overlay::Change;
use redb::{Database, Durability, ReadableDatabase, ReadableTable, TableDefinition};
use std::collections::BTreeMap;
use std::ops::Bound::{Excluded, Unbounded};
use std::time::Instant;

const T: TableDefinition<&[u8], &[u8]> = TableDefinition::new("g");

fn key(i: u64) -> Vec<u8> { [b"DPT\0\x40", &(i.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 24).to_be_bytes()[3..], b"\0\x40\0\x01\0"].concat() }
fn val(i: u64) -> Vec<u8> { format!("PATIENT,NUMBER {i}^M^2450101^^^^^^{i}").into_bytes() }

fn show(what: &str, n: u64, t: Instant) {
    let s = t.elapsed().as_secs_f64();
    println!("{what:<58}{:>12.0} /s{:>9.2} us", n as f64 / s, s * 1e6 / n as f64);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, n) = (std::path::PathBuf::from(&a[1]), a[2].parse::<u64>().unwrap());
    std::fs::create_dir(&dir).unwrap();
    let probes = n.min(200_000);

    let db = Database::builder().set_cache_size(256 << 20).create(dir.join("a.redb")).unwrap();
    let t = Instant::now();
    let w = db.begin_write().unwrap();
    { let mut t = w.open_table(T).unwrap(); for i in 0..n { t.insert(&*key(i), &*val(i)).unwrap(); } }
    w.commit().unwrap();
    show("redb: load in one transaction", n, t);
    let one = |i: u64, d: Durability| {
        let mut w = db.begin_write().unwrap();
        w.set_durability(d).unwrap();
        w.open_table(T).unwrap().insert(&*key(i), &*val(i + 1)).unwrap();
        w.commit().unwrap();
    };
    let m = 20_000;
    let t = Instant::now();
    for i in 0..m { one(i, Durability::None) }
    show("redb: one set per commit, lost if the process dies", m, t);
    let t = Instant::now();
    for i in 0..100 { one(i, Durability::Immediate) }
    show("redb: one set per commit, synced", 100, t);
    let r = db.begin_read().unwrap().open_table(T).unwrap();
    for i in 0..n { r.get(&*key(i)).unwrap(); }
    let t = Instant::now();
    for i in 0..probes { assert!(r.get(&*key(i * 7 % n)).unwrap().map(|v| v.value().to_vec()).is_some()) }
    show("redb: get", probes, t);
    let t = Instant::now();
    let mut k = vec![];
    for _ in 0..probes - 1 { k.push(0); k = r.range(&*k..&[0xFFu8][..]).unwrap().next().unwrap().unwrap().0.value().to_vec() }
    show("redb: next key", probes, t);

    let mut tree = BTreeMap::new();
    for i in 0..n { tree.insert(key(i), val(i)); }
    for (sync, m) in [(false, 100_000), (true, 100)] {
        let mut log = LogFile::create(&dir.join("log"), 0, sync, u64::MAX, None).unwrap();
        let t = Instant::now();
        for i in 0..m {
            let c = Change::Set(key(i % n), val(i + 1));
            log.append(&c).unwrap();
            if let Change::Set(k, v) = c { tree.insert(k, v); }
        }
        show(if sync { "own: one set per commit, synced" } else { "own: one set per commit, survives the process" }, m, t);
    }
    let t = Instant::now();
    for i in 0..probes { assert!(tree.get(&key(i * 7 % n)).cloned().is_some()) }
    show("own: get", probes, t);
    let t = Instant::now();
    let mut k = vec![];
    for _ in 0..probes - 1 { k = tree.range::<[u8], _>((Excluded(&*k), Unbounded)).next().unwrap().0.clone() }
    show("own: next key", probes, t);
}
