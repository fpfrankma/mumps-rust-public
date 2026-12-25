//! With the keys the interpreter uses: `m_value::subs`. A store must walk them in M's order.
mod util;
use m_store::{DiskStore, MemStore, Options, Store};
use m_value::subs::{collate, decode_one, encode};
use m_value::Val;
use util::Rng;

fn subscript(r: &mut Rng) -> Val {
    match r.below(6) {
        0 => Val::Int(r.below(20) as i64 - 10),
        1 => Val::Int((r.next() as i64 % 1_000_000_007) * if r.below(2) == 0 { 1 } else { -1 }),
        2 => Val::str(format!("{}.{}", ["", "-", "7", "-12"][r.below(4)], 1 + r.below(9)).as_bytes()),
        3 => Val::str([&b"0"[..], b"007", b"1E5", b"-", b"\x00", b"\x01", b"a\x00", b"a\x01b", b"\xFF", b"\xFF\xFF"][r.below(10)]),
        _ => Val::str(&(0..1 + r.below(4)).map(|_| b"aAz~ \x00\x01\xFF09"[r.below(10)]).collect::<Vec<_>>()),
    }
}
fn text(k: &[u8]) -> Vec<Vec<u8>> {
    let (mut k, mut v) = (k, vec![]);
    while !k.is_empty() {
        let (s, n) = decode_one(k);
        v.push(s.bytes().into_owned());
        k = &k[n..];
    }
    v
}
fn texts(v: &[Val]) -> Vec<Vec<u8>> { v.iter().map(|s| s.bytes().into_owned()).collect() }

fn walk(s: &dyn Store, seed: u64) {
    let mut r = Rng::new(seed);
    let mut nodes: Vec<Vec<Val>> = (0..3000).map(|_| (0..1 + r.below(3)).map(|_| subscript(&mut r)).collect()).collect();
    for n in &nodes { s.set(1, b"X", &encode(n), b"1").unwrap() }
    let order = |a: &Vec<Val>, b: &Vec<Val>| {
        a.iter().zip(b).map(|(x, y)| collate(x, y)).find(|o| o.is_ne()).unwrap_or(a.len().cmp(&b.len()))
    };
    nodes.sort_by(order);
    nodes.dedup_by(|a, b| texts(a) == texts(b));
    for back in [false, true] {
        let want: Vec<_> = if back { nodes.iter().rev().map(|n| texts(n)).collect() } else { nodes.iter().map(|n| texts(n)).collect() };
        // $QUERY; backwards it needs a node to start from.
        let (mut k, mut got) = (vec![], vec![]);
        if back { k = encode(nodes.last().unwrap()); got.push(text(&k)) }
        while let Some((next, _)) = s.query(1, b"X", &k, back).unwrap() { got.push(text(&next)); k = next }
        assert_eq!(got, want);
        // $ORDER over the first level.
        let mut first: Vec<_> = want.iter().map(|n| n[0].clone()).collect();
        first.dedup();
        let (mut at, mut got) = (vec![], vec![]);
        while let Some(next) = s.order(1, b"X", b"", &at, back).unwrap() { got.extend(text(&next)); at = next }
        assert_eq!(got, first);
    }
    // A kill takes the node and what is below it, nothing beside it.
    for _ in 0..200 {
        let mut top = nodes[r.below(nodes.len())].clone();
        top.truncate(1 + r.below(2));
        s.kill(1, b"X", &encode(&top)).unwrap();
        let t = texts(&top);
        nodes.retain(|n| !texts(n).starts_with(&t));
        let (mut k, mut n) = (vec![], 0);
        while let Some((next, _)) = s.query(1, b"X", &k, false).unwrap() { n += 1; k = next }
        assert_eq!(n, nodes.len());
    }
}

#[test]
fn in_memory() { for seed in 1..4 { walk(&MemStore::new(), seed) } }

#[test]
fn on_disk() {
    let d = std::env::temp_dir().join(format!("m-store-keys-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    walk(&DiskStore::open_with(&d, Options { move_at: 20_000, ..Options::default() }).unwrap(), 9);
    std::fs::remove_dir_all(&d).unwrap();
}
