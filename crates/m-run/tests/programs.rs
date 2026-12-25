//! Runs every tests/m/NAME.m and compares its output with NAME.out, which YottaDB wrote (tests/make_expected.py).
//!
//! known.txt there lists the programs that differ for a known reason. They are shown, but only another one fails the test.
//!
//! `cargo test -p m-run --test programs -- NAME ...` runs only the named ones and shows the first difference.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const ETRAP: &str = "W !,\"ERR \",$ZSTATUS,! H";

fn main() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/m");
    let wanted: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).collect();
    let mut names: Vec<String> = fs::read_dir(&here).unwrap().flatten()
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".out").map(str::to_string))
        .filter(|n| wanted.is_empty() || wanted.contains(n)).collect();
    names.sort();
    let tmp = std::env::temp_dir().join(format!("mrun-{}", std::process::id()));
    let (next, bad) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| for _ in 0..3 {
        s.spawn(|| while let Some(n) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
            if let Err(why) = one(&here, &tmp.join(n), n) { bad.lock().unwrap().push((n.clone(), why)) }
        });
    });
    let _ = fs::remove_dir_all(&tmp);
    let mut bad = bad.into_inner().unwrap();
    bad.sort();
    for (n, why) in &bad { println!("--- {n}: {why}") }
    println!("programs: {} of {} give YottaDB's output", names.len() - bad.len(), names.len());
    let list = fs::read_to_string(here.join("known.txt")).unwrap();
    let known: HashSet<&str> = list.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_whitespace().next()).collect();
    let differs = |n: &str| bad.iter().any(|(b, _)| b == n);
    let repaired: Vec<_> = known.iter().filter(|k| names.iter().any(|n| n == *k) && !differs(k)).collect();
    if !repaired.is_empty() { println!("known.txt lists these, but they are the same now: {repaired:?}") }
    let new: Vec<_> = bad.iter().map(|b| &b.0).filter(|n| !known.contains(n.as_str())).collect();
    if !new.is_empty() {
        println!("not in known.txt: {new:?}");
        std::process::exit(1)
    }
}

/// target/.../examples/mrun, above wherever Cargo has put this test: that place is not the same in all its versions.
fn program() -> PathBuf {
    let me = std::env::current_exe().unwrap();
    let name = if cfg!(windows) { "examples/mrun.exe" } else { "examples/mrun" };
    me.ancestors().map(|d| d.join(name)).find(|p| p.is_file()).expect("mrun is not built")
}

fn one(here: &Path, dir: &Path, name: &str) -> Result<(), String> {
    fs::create_dir_all(dir).unwrap();
    let src = String::from_utf8(fs::read(here.join(format!("{name}.m"))).unwrap()).unwrap().replace("\r\n", "\n");
    let mut file = name.to_string();
    let mut text = String::new();
    for l in src.split_inclusive('\n') {
        match l.strip_prefix("#ROUTINE ") {
            Some(next) => {
                fs::write(dir.join(file + ".m"), &text).unwrap();
                file = next.trim().replace('%', "_");
                text.clear();
            }
            None => text.push_str(l),
        }
    }
    fs::write(dir.join(file + ".m"), &text).unwrap();
    let input = here.join(format!("{name}.in"));
    let input = if input.exists() { fs::File::open(input).unwrap().into() } else { Stdio::null() };
    let out = dir.join(".res");
    let f = fs::File::create(&out).unwrap();
    let mut p = Command::new(program()).args(["--etrap", ETRAP, "-run", name]).current_dir(dir).stdin(input)
        .stdout(f.try_clone().unwrap()).stderr(f).spawn().map_err(|e| e.to_string())?;
    let end = Instant::now() + Duration::from_secs(20);
    while p.try_wait().unwrap().is_none() {
        if Instant::now() > end { let _ = p.kill(); let _ = p.wait(); return Err("still running after 20 s".into()) }
        std::thread::sleep(Duration::from_millis(5));
    }
    let norm = |b: Vec<u8>| String::from_utf8_lossy(&b).replace("\r\n", "\n");
    let (got, want) = (norm(fs::read(&out).unwrap()), norm(fs::read(here.join(format!("{name}.out"))).unwrap()));
    if got == want { return Ok(()) }
    let (mut g, mut w) = (got.lines(), want.lines());
    for i in 1.. {
        match (w.next(), g.next()) {
            (None, None) => return Err("only the line ends differ".into()),
            (a, b) if a == b => {}
            (a, b) => return Err(format!("line {i}\n    want {}\n    got  {}", a.unwrap_or("(end)"), b.unwrap_or("(end)"))),
        }
    }
    unreachable!()
}
