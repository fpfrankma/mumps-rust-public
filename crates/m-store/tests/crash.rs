//! Logs that are cut short, damaged or incomplete, made byte by byte. The real kills are in kill.rs.
mod util;
use m_store::engine::Log;
use m_store::log::LogFile;
use m_store::overlay::{Change, Overlay};
use m_store::range::{after_tree, flat};
use m_store::{DiskStore, Options, Store};
use std::path::{Path, PathBuf};
use util::{key, one_sub, sub};

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("m-store-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn open(d: &Path) -> DiskStore { DiskStore::open_split(d, Options { cache: 1 << 20, ..Options::default() }, Some(one_sub)).unwrap() }

/// Commit `i` sets ^N to i, and replaces what is below ^D by two nodes.
fn commit(i: u64) -> Change {
    let (d, v) = (flat(b"D", b""), i.to_string().into_bytes());
    let mut o = Overlay::default();
    o.kill(&d, &after_tree(&d));
    for s in ["x", "y"] { o.set([d.clone(), sub(&format!("{s}{i}"))].concat(), v.clone()) }
    o.set(flat(b"N", b""), v);
    Change::Many(o)
}
fn write(path: &Path, from: u64, to: u64) -> Vec<u64> {
    let mut l = LogFile::create(path, from - 1, false, u64::MAX / 8, None).unwrap();
    let mut ends = vec![l.len];
    for i in from..=to {
        l.append(&commit(i)).unwrap();
        ends.push(l.len);
    }
    ends
}
/// The number of the commit whose state the store is in; panics if it is no commit's state.
fn state(s: &DiskStore) -> u64 {
    let n = s.get(1, b"N", b"").unwrap().map_or(0, |v| String::from_utf8(v).unwrap().parse().unwrap());
    let (mut k, mut found) = (vec![], vec![]);
    while let Some((next, v)) = s.query(1, b"D", &k, false).unwrap() { found.push((next.clone(), v)); k = next }
    let v = n.to_string().into_bytes();
    let want: Vec<_> = ["x", "y"].iter().filter(|_| n > 0).map(|s| (key(&[&format!("{s}{n}")]), v.clone())).collect();
    assert_eq!(found, want, "commit {n} is not whole");
    n
}

#[test]
fn log_cut_at_every_byte() {
    let d = folder("cut");
    let ends = write(&d.join("whole"), 1, 4);
    let whole = std::fs::read(d.join("whole")).unwrap();
    for cut in 0..=whole.len() {
        let _ = std::fs::remove_file(d.join("base.redb"));
        std::fs::write(d.join("log.1"), &whole[..cut]).unwrap();
        let want = ends.iter().filter(|e| **e <= cut as u64).count().saturating_sub(1) as u64;
        assert_eq!(state(&open(&d)), want, "cut at {cut}");
        // Closed cleanly: all of it is in the file, and no log is left.
        if cut % 16 == 0 {
            assert_eq!((state(&open(&d)), std::fs::read_dir(&d).unwrap().count()), (want, 3), "after a second start");
        }
    }
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn log_with_a_damaged_byte() {
    let d = folder("damage");
    let ends = write(&d.join("whole"), 1, 4);
    let whole = std::fs::read(d.join("whole")).unwrap();
    for at in 0..whole.len() {
        let _ = std::fs::remove_file(d.join("base.redb"));
        let mut b = whole.clone();
        b[at] ^= 0x10;
        std::fs::write(d.join("log.1"), b).unwrap();
        // Everything before the damaged record, nothing from it on.
        let want = ends.iter().filter(|e| **e <= at as u64).count().saturating_sub(1) as u64;
        assert_eq!(state(&open(&d)), want, "damage at {at}");
    }
    std::fs::remove_dir_all(&d).unwrap();
}

/// After a power cut a later log can be there although the end of the one before it is lost.
#[test]
fn gap_between_logs() {
    let d = folder("gap");
    let ends = write(&d.join("log.1"), 1, 5);
    write(&d.join("log.2"), 6, 8);
    let whole = std::fs::read(d.join("log.1")).unwrap();
    std::fs::write(d.join("log.1"), &whole[..ends[3] as usize + 5]).unwrap();
    let s = open(&d);
    assert_eq!(state(&s), 3);
    // Commits 4 to 6 are now other ones, and the old 6 to 8 must never come back.
    for i in 4..7 { s.set(1, b"Z", &key(&[&i.to_string()]), b"").unwrap() }
    drop(s);
    let s = open(&d);
    assert_eq!((state(&s), s.data(1, b"Z", &key(&["6"])).unwrap()), (3, 1));
    drop(s);
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn several_logs_in_a_row() {
    let d = folder("row");
    write(&d.join("log.7"), 1, 3);
    write(&d.join("log.8"), 4, 4);
    write(&d.join("log.10"), 5, 9);
    assert_eq!(state(&open(&d)), 9);
    // The file now holds commit 9; an old log that could not be deleted changes nothing.
    write(&d.join("log.3"), 2, 6);
    assert_eq!(state(&open(&d)), 9);
    std::fs::remove_dir_all(&d).unwrap();
}

/// The logs alone are not the whole database then. They must be left as they are, for when the file is put back.
#[test]
fn missing_database_file() {
    let d = folder("missing");
    write(&d.join("log.3"), 4, 6);
    let before = std::fs::read(d.join("log.3")).unwrap();
    assert!(DiskStore::open(&d).is_err());
    assert_eq!(std::fs::read(d.join("log.3")).unwrap(), before);
    assert!(!d.join("base.redb").exists());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn second_opening_is_refused() {
    let d = folder("twice");
    let s = open(&d);
    assert!(DiskStore::open(&d).is_err());
    drop(s);
    assert_eq!(state(&open(&d)), 0);
    std::fs::remove_dir_all(&d).unwrap();
}
