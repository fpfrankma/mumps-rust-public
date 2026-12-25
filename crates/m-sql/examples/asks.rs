//! For harness/sql.py: answers many queries in one process, and shows that they change nothing.
//!
//! `asks DB QUERIES OUT [--sum]`: one query per line. OUT gets for each a line `#rows` with the rows' values behind it, each as
//! its length, a colon and its bytes, or a line `!error`. The queries see a store that ends the program when anybody writes. With
//! --sum, standard output also says how many nodes the database has and their checksum, before and after.

use m_store::{Bytes, DiskStore, SRes, Store};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Only reading gets through.
struct Glass<'a>(&'a dyn Store);

impl Store for Glass<'_> {
    fn get(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<Option<Bytes>> { self.0.get(job, name, key) }
    fn data(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<u8> { self.0.data(job, name, key) }
    fn order(&self, job: u32, name: &[u8], parent: &[u8], last: &[u8], back: bool) -> SRes<Option<Bytes>> { self.0.order(job, name, parent, last, back) }
    fn query(&self, job: u32, name: &[u8], key: &[u8], back: bool) -> SRes<Option<(Bytes, Bytes)>> { self.0.query(job, name, key, back) }
    fn order_name(&self, job: u32, name: &[u8], back: bool) -> SRes<Option<Bytes>> { self.0.order_name(job, name, back) }
    fn t_start(&self, job: u32) -> SRes<()> { self.0.t_start(job) }
    fn t_commit(&self, job: u32) -> SRes<()> { self.0.t_commit(job) }
    fn t_rollback(&self, job: u32, to_level: u32) -> SRes<()> { self.0.t_rollback(job, to_level) }
    fn t_level(&self, job: u32) -> u32 { self.0.t_level(job) }
    fn end_job(&self, job: u32) { self.0.end_job(job) }
    fn set(&self, _: u32, name: &[u8], _: &[u8], _: &[u8]) -> SRes<()> { written(name) }
    fn kill(&self, _: u32, name: &[u8], _: &[u8]) -> SRes<()> { written(name) }
    fn kill_node(&self, _: u32, name: &[u8], _: &[u8]) -> SRes<()> { written(name) }
    fn update(&self, _: u32, name: &[u8], _: &[u8], _: &mut dyn FnMut(Option<&[u8]>) -> Bytes) -> SRes<Bytes> { written(name) }
}
fn written(name: &[u8]) -> ! { panic!("a query wrote to ^{}", String::from_utf8_lossy(name)) }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let store = DiskStore::open(Path::new(&a[0])).expect("the database");
    let queries = std::fs::read_to_string(&a[1]).expect("the queries");
    let mut out = BufWriter::new(std::fs::File::create(&a[2]).expect("the output"));
    let sums = a.iter().any(|w| w == "--sum");
    if sums { println!("before: {}", sum(&store)) }
    let start = std::time::Instant::now();
    let queries: Vec<&str> = queries.lines().collect();
    // Three at a time, each thread a job of its own.
    let answers: Vec<Vec<Vec<u8>>> = std::thread::scope(|t| {
        let work = |i: usize| { let (q, s) = (&queries, &store); move || q.iter().skip(i).step_by(3).map(|q| answer(s, i as u32 + 1, q)).collect() };
        [0, 1, 2].map(|i| t.spawn(work(i))).map(|h| h.join().unwrap()).to_vec()
    });
    for i in 0..queries.len() { out.write_all(&answers[i % 3][i / 3]).unwrap() }
    out.flush().unwrap();
    println!("{} queries in {:.1} s, no writes", queries.len(), start.elapsed().as_secs_f64());
    if sums { println!("after: {}", sum(&store)) }
}

fn answer(store: &dyn Store, job: u32, q: &str) -> Vec<u8> {
    match m_sql::query(&Glass(store), job, q) {
        Err(e) => format!("!{}\n", e.replace('\n', " ")).into_bytes(),
        Ok(r) => {
            let mut o = format!("#{}\n", r.rows.len()).into_bytes();
            for v in r.rows.iter().flatten() { o.extend(format!("{}:", v.len()).bytes()); o.extend(v) }
            o.push(b'\n');
            o
        }
    }
}

/// Over the names, keys and values of all globals. Three threads share the globals; the sum of their hashes does not depend on
/// who takes which.
fn sum(s: &dyn Store) -> String {
    let mut names = vec![vec![]];
    while let Some(n) = s.order_name(1, &names[names.len() - 1], false).unwrap() { names.push(n) }
    let next = AtomicUsize::new(1);
    let work = || {
        let (mut nodes, mut all) = (0u64, 0u64);
        while let Some(name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
            let (n, h) = global(s, name);
            (nodes, all) = (nodes + n, all.wrapping_add(h));
        }
        (nodes, all)
    };
    let parts: Vec<_> = std::thread::scope(|t| [0; 3].map(|_| t.spawn(work)).map(|h| h.join().unwrap()).to_vec());
    let (nodes, all) = parts.iter().fold((0, 0u64), |a, b| (a.0 + b.0, a.1.wrapping_add(b.1)));
    format!("{nodes} nodes, checksum {all:016x}")
}

fn global(s: &dyn Store, name: &[u8]) -> (u64, u64) {
    let (mut h, mut n, mut key) = (0xcbf2_9ce4_8422_2325u64, 0, vec![]);
    let mut add = |b: &[u8]| {
        h = (h ^ b.len() as u64).wrapping_mul(0x100_0000_01b3);
        for x in b { h = (h ^ *x as u64).wrapping_mul(0x100_0000_01b3) }
    };
    add(name);
    if let Some(v) = s.get(1, name, &[]).unwrap() { add(&v); n += 1 }
    while let Some((k, v)) = s.query(1, name, &key, false).unwrap() { add(&k); add(&v); n += 1; key = k }
    (n, h)
}
