//! Runs the real program against what YottaDB did: M programs that use files, pipes and sockets, runs with a standard input that is
//! no terminal, and typed terminal sessions. The saved answers and the scripts that made them are in crates/m-run/tests/dev.
//! `known.txt` there lists what differs for reasons outside the devices; everything else must be the same.
//!
//! Everything is done twice: by a program on its own, and by one that a server on the same computer runs, with the same results.
//!
//! The programs use sh and a few Unix tools (on Windows: Git's) and TCP on 127.0.0.1.

use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod common;
use common::{finish, Folder, Server, EXE};

fn saved(part: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../m-run/tests/dev").join(part) }

fn unescape(s: &str) -> Vec<u8> {
    let (b, mut i, mut o) = (s.as_bytes(), 0, vec![]);
    while i < b.len() {
        match (b[i], b.get(i + 1)) {
            (b'\\', Some(b'n')) => { o.push(b'\n'); i += 2 }
            (b'\\', Some(b'x')) => { o.push(u8::from_str_radix(&s[i + 2..i + 4], 16).unwrap()); i += 4 }
            (c, _) => { o.push(c); i += 1 }
        }
    }
    o
}

fn known(part: &str, words: usize) -> HashSet<String> {
    let t = std::fs::read_to_string(saved(part).join("known.txt")).unwrap();
    t.lines().filter(|l| !l.starts_with('#')).map(|l| l.split(' ').take(words).collect::<Vec<_>>().join(" ")).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum How { Alone, Guest }

/// The arguments that make a program a guest of a server of its own, with an empty database like the one of a program alone.
fn server(how: How, d: &Folder) -> (Option<Server>, Vec<String>) {
    if how == How::Alone { return (None, vec![]) }
    // Beside the folder, where programs that look at their files do not see it.
    let db = d.0.with_extension("db");
    let s = Server::new(&db);
    (Some(s), vec!["--db".into(), db.to_string_lossy().into_owned()])
}
fn stopped(s: Option<Server>) {
    let Some(mut s) = s else { return };
    assert_eq!(s.stop(), (0, 0), "a server does not stop");
    let _ = std::fs::remove_dir_all(&s.db);
}

/// Output and exit code of the engine. Standard error is part of the output. The input comes from a file or, as ZSHOW "D" can tell,
/// through a pipe.
fn run(dir: &Path, args: &[String], input: &[u8], from_file: bool) -> (Vec<u8>, i32) {
    let (mut r, w) = std::io::pipe().unwrap();
    let mut c = Command::new(EXE);
    c.args(args).current_dir(dir).env("M_MESSAGES", "1").env_remove("M_PROMPT").env_remove("M_LISTEN").stderr(w.try_clone().unwrap()).stdout(w);
    let name = dir.with_extension("stdin");
    if from_file {
        std::fs::write(&name, input).unwrap();
        c.stdin(std::fs::File::open(&name).unwrap());
    } else {
        c.stdin(Stdio::piped());
    }
    let mut p = c.spawn().unwrap();
    drop(c);
    if let Some(mut i) = p.stdin.take() { let _ = i.write_all(input); }
    let read = std::thread::spawn(move || { let mut o = vec![]; let _ = r.read_to_end(&mut o); o });
    let code = finish(&mut p, Duration::from_secs(50));
    if from_file { let _ = std::fs::remove_file(&name); }
    (read.join().unwrap(), code)
}

/// Does all the work on a few threads and gives the results in order.
fn parallel<T: Send + 'static, U: Send + 'static>(work: Vec<T>, threads: usize, f: fn(T) -> U) -> Vec<U> {
    let queue = Arc::new(Mutex::new(work.into_iter().enumerate().collect::<BTreeMap<_, _>>()));
    let done = Arc::new(Mutex::new(BTreeMap::new()));
    let all: Vec<_> = (0..threads).map(|_| {
        let (queue, done) = (queue.clone(), done.clone());
        std::thread::spawn(move || loop {
            let next = queue.lock().unwrap().pop_first();
            let Some((i, t)) = next else { return };
            let r = f(t);
            done.lock().unwrap().insert(i, r);
        })
    }).collect();
    for t in all { t.join().unwrap() }
    let results = std::mem::take(&mut *done.lock().unwrap());
    results.into_values().collect()
}

type Played = Vec<(String, Option<String>)>;

/// Many cases wait for a tenth of a second, which can be too short on a busy computer. So what differs is played again, up to
/// five times in all and one group at a time; what is really wrong stays wrong. Repeats are reported.
fn patient(mut once: impl FnMut() -> Played) -> Played {
    static ONE: Mutex<()> = Mutex::new(());
    let mut all = once();
    for _ in 0..4 {
        if all.iter().all(|(_, bad)| bad.is_none()) { break }
        let _alone = ONE.lock().unwrap_or_else(|e| e.into_inner());
        for ((name, bad), (_, again)) in all.iter_mut().zip(once()) {
            if bad.is_some() && again.is_none() { println!("  {name}: the same only when repeated"); *bad = None }
        }
    }
    all
}

/// Fails for differences that known.txt does not explain.
fn judge(what: &str, total: usize, bad: Vec<(String, String)>, known: &HashSet<String>) {
    println!("{what}: {} of {total} the same", total - bad.len());
    let repaired: Vec<_> = known.iter().filter(|k| !bad.iter().any(|(n, _)| n == *k)).collect();
    if !repaired.is_empty() { println!("  known.txt lists these, but they are the same now: {repaired:?}") }
    let new: Vec<_> = bad.into_iter().filter(|(n, _)| !known.contains(n)).map(|(n, t)| format!("--- {n}\n{t}")).collect();
    assert!(new.is_empty(), "{} differences:\n{}", new.len(), new.join("\n"));
}

// ---- files, pipes, sockets ----

/// `prefix` followed by `min` digits or more becomes `prefix` and `to`, if `then` follows.
fn digits(b: &[u8], prefix: &[u8], min: usize, then: &[u8], to: &[u8]) -> Vec<u8> {
    let (mut o, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        let n = if b[i..].starts_with(prefix) { b[i + prefix.len()..].iter().take_while(|c| c.is_ascii_digit()).count() } else { 0 };
        let end = i + prefix.len() + n;
        if n >= min && b[end.min(b.len())..].starts_with(then) {
            o.extend_from_slice(prefix);
            o.extend_from_slice(to);
            i = end;
        } else {
            o.push(b[i]);
            i += 1;
        }
    }
    o
}

fn replace(b: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let (mut o, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        if b[i..].starts_with(from) { o.extend_from_slice(to); i += from.len() } else { o.push(b[i]); i += 1 }
    }
    o
}

/// What differs from run to run, as files.py replaces it: folder, process numbers, socket handles, ports.
fn tidy(b: Vec<u8>, dir: &Path) -> Vec<u8> {
    let mut b = replace(&b, dir.to_string_lossy().replace('\\', "/").as_bytes(), b"<D>");
    b.retain(|c| *c != b'\r');
    for (prefix, min, then, to) in [(" k", 1, " b", "<pid>"), ("h", 13, "", "<n>"), (" DESC=", 1, "", "<n>"), ("@", 4, " ", "<port>"), (" PORT=", 1, "", "<port>")] {
        b = digits(&b, prefix.as_bytes(), min, then.as_bytes(), to.as_bytes());
    }
    // LISTENING|name|port
    let mut o = vec![];
    for (i, l) in b.split(|c| *c == b'\n').enumerate() {
        if i > 0 { o.push(b'\n') }
        match l.windows(10).position(|w| w == b"LISTENING|").and_then(|p| Some(p + 11 + l[p + 10..].iter().position(|c| *c == b'|')?)) {
            Some(p) => { o.extend(&l[..p - 1]); o.extend(digits(&l[p - 1..], b"|", 1, b"", b"<port>")) }
            None => o.extend(l),
        }
    }
    o
}

/// The parts of the output by case; they begin with `N> `.
fn cases(b: &[u8]) -> BTreeMap<i32, Vec<String>> {
    let (mut m, mut n) = (BTreeMap::<i32, Vec<String>>::new(), -1);
    for l in String::from_utf8_lossy(b).split('\n') {
        if let Some((d, _)) = l.split_once("> ") { if let Ok(k) = d.parse() { if d.bytes().all(|c| c.is_ascii_digit()) { n = k } } }
        m.entry(n).or_default().push(l.to_string());
    }
    m
}

fn program((name, how): (String, How)) -> Played { patient(|| play_program(&name, how)) }
fn play_program(name: &str, how: How) -> Played {
    let d = Folder::new();
    let (server, mut args) = server(how, &d);
    let text = std::fs::read_to_string(saved("files").join(format!("{name}.m"))).unwrap();
    std::fs::create_dir(d.0.join("r")).unwrap();
    std::fs::write(d.0.join("r/A.m"), text.replace("{M}", &EXE.replace('\\', "/"))).unwrap();
    let want = cases(&std::fs::read(saved("files").join(format!("{name}.out"))).unwrap());
    args.extend(["--routines", "r", "-run", "A"].map(String::from));
    let (out, _) = run(&d.0, &args, b"in1\nin2\n", true);
    stopped(server);
    let mut got = cases(&tidy(out, &d.0));
    // Before the first case stand the compiler's messages, which are not the devices' matter.
    want.into_iter().filter(|(n, _)| *n >= 0).map(|(n, w)| {
        let g = got.remove(&n).unwrap_or_default();
        (format!("{name} {n}"), (w != g).then(|| format!("YottaDB:\n{}\nours:\n{}", w.join("\n"), g.join("\n"))))
    }).collect()
}

#[test]
fn files_pipes_and_sockets() { files(How::Alone) }
#[test]
fn files_pipes_and_sockets_of_a_guest() { files(How::Guest) }

fn files(how: How) {
    let mut names: Vec<String> = std::fs::read_dir(saved("files")).unwrap().flatten()
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".out").map(String::from)).collect();
    names.sort();
    let all: Vec<_> = parallel(names.into_iter().map(|n| (n, how)).collect(), 12, program).into_iter().flatten().collect();
    let total = all.len();
    let bad = all.into_iter().filter_map(|(n, b)| Some((n, b?))).collect();
    judge("cases", total, bad, &known("files", 2));
}

// ---- standard input that is not a terminal, arguments, exit codes ----

/// As the shell takes them apart: blanks, and single quotes around what has blanks in it.
fn words(s: &str) -> Vec<String> {
    let (mut o, mut quoted) = (vec![], false);
    let mut w: Option<String> = None;
    for c in s.chars() {
        match c {
            '\'' => { quoted = !quoted; w.get_or_insert_default(); }
            ' ' if !quoted => o.extend(w.take()),
            c => w.get_or_insert_default().push(c),
        }
    }
    o.extend(w);
    o
}

#[test]
fn runs_without_a_terminal() { runs(How::Alone) }
#[test]
fn runs_without_a_terminal_of_a_guest() { runs(How::Guest) }

fn runs(how: How) {
    let d = Folder::new();
    for l in std::fs::read_to_string(saved("runs/routines.txt")).unwrap().lines() {
        let (n, t) = l.split_once('\t').unwrap();
        std::fs::write(d.0.join(format!("{n}.m")), unescape(t)).unwrap();
    }
    let text = std::fs::read_to_string(saved("runs/cases.txt")).unwrap();
    let mut bad = vec![];
    for l in text.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        let (server, mut args) = server(how, &d);
        args.extend(words(f[1]));
        let (out, code) = run(&d.0, &args, &unescape(f[2]), false);
        stopped(server);
        let out = replace(&out, d.0.to_string_lossy().replace('\\', "/").as_bytes(), b"<D>");
        // The system keeps eight bits of the code.
        let (want, code) = (unescape(f[4]), code & 255);
        if code.to_string() != f[3] || out != want {
            bad.push((f[0].to_string(), format!("YottaDB: exit {} {}\nours:    exit {code} {}", f[3], want.escape_ascii(), out.escape_ascii())));
        }
    }
    judge("runs", text.lines().count(), bad, &known("runs", 1));
}

// ---- the terminal ----

struct Seen { all: Vec<u8>, tail: usize, last: Instant, gone: bool }

/// Types what the scenario says at the moments it says, as ptyrun.py did with YottaDB: `<` waits for a text, `=` for so many
/// milliseconds of silence, `~` just waits, `>` types.
fn session((name, how): (String, How)) -> (String, Option<String>) {
    let text = std::fs::read_to_string(saved("tty").join(format!("{name}.case"))).unwrap();
    let d = Folder::new();
    let (mut size, mut entry, mut patience, mut steps) = ("66,300".to_string(), None, 8.0, vec![]);
    for l in text.lines() {
        let (k, v) = l.split_once(' ').unwrap();
        match k {
            "size" => size = v.replace(' ', ","),
            "run" => entry = Some(v),
            "patience" => patience = v.parse().unwrap(),
            "file" => { let (n, t) = v.split_once(' ').unwrap(); std::fs::write(d.0.join(format!("{}.m", n.replace('%', "_"))), unescape(t)).unwrap() }
            _ => steps.push((k, v)),
        }
    }
    let (server, args) = server(how, &d);
    let (mut r, w) = std::io::pipe().unwrap();
    let mut c = Command::new(EXE);
    c.args(args).args(["--tty-size", &size]).current_dir(&d.0).env("M_PROMPT", "@>").env("M_MESSAGES", "1").stdin(Stdio::piped()).stderr(w.try_clone().unwrap()).stdout(w);
    if let Some(e) = entry { c.args(["-run", e]); }
    let mut p = c.spawn().unwrap();
    drop(c);
    let mut keys = p.stdin.take().unwrap();
    let seen = Arc::new(Mutex::new(Seen { all: vec![], tail: 0, last: Instant::now(), gone: false }));
    let s2 = seen.clone();
    let reader = std::thread::spawn(move || {
        let mut b = [0; 65536];
        while let Ok(n) = r.read(&mut b) {
            let mut s = s2.lock().unwrap();
            if n == 0 { s.gone = true; break }
            s.all.extend_from_slice(&b[..n]);
            s.last = Instant::now();
        }
    });
    let nap = || std::thread::sleep(Duration::from_millis(4));
    for (k, v) in steps {
        if seen.lock().unwrap().gone { break }
        match k {
            ">" => {
                { let mut s = seen.lock().unwrap(); s.tail = s.all.len(); s.last = Instant::now(); }
                if keys.write_all(&unescape(v)).and_then(|_| keys.flush()).is_err() { break }
            }
            "<" => {
                let (w, end) = (unescape(v), Instant::now() + Duration::from_secs_f64(patience));
                let found = || { let s = seen.lock().unwrap(); (s.all[s.tail..].windows(w.len()).any(|x| x == w), s.gone) };
                loop { let (f, gone) = found(); if f || gone || Instant::now() > end { break } nap() }
                if !found().0 { seen.lock().unwrap().all.extend([b"[[no: ", &w[..], b"]]"].concat()); break }
            }
            "~" => std::thread::sleep(Duration::from_millis(v.parse().unwrap())),
            _ => {
                let (quiet, since) = (Duration::from_millis(v.parse().unwrap()), Instant::now());
                loop { let s = seen.lock().unwrap(); if s.gone || s.last.max(since).elapsed() >= quiet { break } drop(s); nap() }
            }
        }
    }
    let end = Instant::now() + Duration::from_millis(500);
    while !seen.lock().unwrap().gone && Instant::now() < end { nap() }
    let _ = p.kill();
    let _ = p.wait();
    let _ = reader.join();
    stopped(server);
    let got = std::mem::take(&mut seen.lock().unwrap().all);
    // The only thing about YottaDB's side that is not the same every time: which pseudo-terminal it got.
    let want = digits(&std::fs::read(saved("tty").join(format!("{name}.out"))).unwrap(), b"/dev/pts/", 1, b"", b"0");
    let why = (got != want).then(|| {
        let at = got.iter().zip(&want).take_while(|(a, b)| a == b).count();
        let part = |b: &[u8]| b[at.saturating_sub(40).min(b.len())..(at + 160).min(b.len())].escape_ascii().to_string();
        format!("from byte {}\nYottaDB: {}\nours:    {}", at.saturating_sub(40), part(&want), part(&got))
    });
    (name, why)
}

#[test]
fn terminal_sessions() { sessions(How::Alone) }
#[test]
fn terminal_sessions_of_a_guest() { sessions(How::Guest) }

fn sessions(how: How) {
    let mut names: Vec<String> = std::fs::read_dir(saved("tty")).unwrap().flatten()
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".case").map(String::from)).collect();
    names.sort();
    let total = names.len();
    let bad = parallel(names.into_iter().map(|n| (n, how)).collect(), 4, session).into_iter().filter_map(|(n, b)| Some((n, b?))).collect();
    judge("transcripts", total, bad, &known("tty", 1));
}
