//! 20,000 random operations with nested transactions, against what YottaDB answered (data/ops.txt, made by data/ask_tx.py).
mod util;
use m_store::{DiskStore, MemStore, Options, Store};
use util::{key, one_sub, sub};

fn text(k: &[u8]) -> String {
    let (mut k, mut v) = (k, vec![]);
    while !k.is_empty() {
        let n = one_sub(k);
        v.push(String::from_utf8(k[1..n - 1].to_vec()).unwrap());
        k = &k[n..];
    }
    v.join("\",\"")
}

fn run(s: &dyn Store) {
    let all = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/ops.txt")).unwrap();
    let mut n = 0;
    for (i, line) in all.lines().enumerate() {
        let (op, want) = line.split_once('\t').unwrap();
        let p: Vec<&str> = op.split('|').collect();
        let name = p.get(1).copied().unwrap_or("").as_bytes();
        let subs: Vec<&str> = p.get(2).map_or(vec![], |s| s.split(',').filter(|x| !x.is_empty()).collect());
        let (k, back) = (key(&subs), p.last() == Some(&"-1"));
        let level = |s: &dyn Store| s.t_level(1).to_string();
        let got = match p[0] {
            "get" => s.get(1, name, &k).unwrap().map_or("-".into(), |v| String::from_utf8(v).unwrap()),
            "set" => { s.set(1, name, &k, p[3].as_bytes()).unwrap(); String::new() }
            "kill" => { s.kill(1, name, &k).unwrap(); String::new() }
            "zkill" => { s.kill_node(1, name, &k).unwrap(); String::new() }
            "data" => s.data(1, name, &k).unwrap().to_string(),
            "add" => String::from_utf8(s.update(1, name, &k, &mut |o| {
                let o: i64 = o.map_or(0, |o| std::str::from_utf8(o).unwrap().parse().unwrap());
                (o + 1).to_string().into_bytes()
            }).unwrap()).unwrap(),
            "order" => {
                let from = if p[3].is_empty() { vec![] } else { sub(p[3]) };
                s.order(1, name, &k, &from, back).unwrap().map_or(String::new(), |r| text(&r))
            }
            "query" => s.query(1, name, &k, back).unwrap().map_or(String::new(), |(k, _)| {
                let n = std::str::from_utf8(name).unwrap();
                if k.is_empty() { format!("^{n}") } else { format!("^{n}(\"{}\")", text(&k)) }
            }),
            "name" => s.order_name(1, name, p[2] == "-1").unwrap().map_or(String::new(), |n| format!("^{}", String::from_utf8(n).unwrap())),
            "start" => { s.t_start(1).unwrap(); level(s) }
            "commit" => { s.t_commit(1).unwrap(); level(s) }
            "rollback" => { s.t_rollback(1, p[1].parse().unwrap()).unwrap(); level(s) }
            x => panic!("{x}"),
        };
        assert_eq!(got, want, "line {}: {op}", i + 1);
        n += 1;
    }
    assert_eq!(n, 20_000);
}

#[test]
fn in_memory() { run(&MemStore::new().with_split(one_sub)) }

#[test]
fn on_disk() {
    let d = std::env::temp_dir().join(format!("m-store-oracle-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    run(&DiskStore::open_split(&d, Options { move_at: 20_000, cache: 1 << 20, ..Options::default() }, Some(one_sub)).unwrap());
    std::fs::remove_dir_all(&d).unwrap();
}
