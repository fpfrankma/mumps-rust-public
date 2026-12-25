//! Nothing may stop the parser: damaged lines, and lines nested deeper than anyone writes.

use m_parse::{check_routine, parse_args, parse_commands, parse_expr, parse_pattern_text, print};
use std::path::{Path, PathBuf};

/// xorshift; the same lines on every run.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

fn some_files(d: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(d) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() { some_files(&p, out) } else if p.extension().is_some_and(|x| x == "m") { out.push(p) }
    }
}
/// Lines of VistA where it is present, and always those of our own.
fn lines() -> Vec<Vec<u8>> {
    let mut files = vec![];
    some_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reference/vista-code/Packages"), &mut files);
    files.sort();
    let step = (files.len() / 400).max(1);
    let mut all: Vec<Vec<u8>> = vec![];
    for f in files.iter().step_by(step) {
        all.extend(std::fs::read(f).unwrap_or_default().split(|c| *c == b'\n').map(<[u8]>::to_vec));
    }
    all.extend(include_bytes!("data/lines.txt").split(|c| *c == b'\n').map(<[u8]>::to_vec));
    all.retain(|l| l.len() > 1);
    all
}

/// Delete, double, swap or replace a byte, or cut the line.
fn damage(l: &mut Vec<u8>, dice: &mut Dice) {
    if l.is_empty() { return }
    let (i, j) = (dice.roll(l.len()), dice.roll(l.len()));
    match dice.roll(6) {
        0 => { l.remove(i); }
        1 => l.insert(i, l[i]),
        2 => l.swap(i, j),
        3 => l.truncate(i),
        4 => l[i] = b"\"()@^$,:'= .;|[]\x00\xff"[dice.roll(18)],
        _ => { let part = l[i.min(j)..i.max(j)].to_vec(); l.extend(part) }
    }
}

#[test]
fn damaged_lines() {
    let (all, mut dice) = (lines(), Dice(0x9E37_79B9_7F4A_7C15));
    for n in 0..300_000 {
        let mut l = all[dice.roll(all.len())].clone();
        for _ in 0..=dice.roll(3) { damage(&mut l, &mut dice) }
        let (r, _) = check_routine(b"T", &l);
        // The other ways in, and the printer, on some of them
        if n % 8 == 0 {
            print::tree(&r);
            let _ = (parse_commands(&l), parse_expr(&l), parse_pattern_text(&l));
            for c in ["SET", "DO", "KILL", "WRITE", "READ", "OPEN", "ZWRITE", "GOTO", "LOCK"] { let _ = parse_args(c, &l); }
        }
    }
}

/// In 1 MB of stack, which is what a thread on Windows may have, reading, printing and dropping must all come back.
#[test]
fn deep_lines() {
    let n = 10_000;
    let same = |open: &str, middle: &str, close: &str| format!("{}{middle}{}", open.repeat(n), close.repeat(n));
    let lines = [
        format!(" S A={}", same("(", "1", ")")), format!(" S A={}", "(".repeat(n)),
        format!(" S A={}1", "-".repeat(n)), format!(" S A={}1", "'".repeat(n)), format!(" S A=1{}", "+1".repeat(n)), format!(" S A=1{}", "_(1".repeat(n)),
        format!(" S A={}", same("$L(", "1", ")")), format!(" S A={}", same("$S(1:", "1", ")")), format!(" S A={}", same("B(", "1", ")")),
        format!(" S A={}", same("^B(", "1", ")")), format!(" S A={}B", "@".repeat(n)), format!(" S A={}", same("@B@(", "1", ")")),
        format!(" S A={}", same("$$F(", "1", ")")), format!(" S A={}", same("^|", "1", "|B")), format!(" I A?{}", same("1(", "1N", ")")),
        format!(" {}", "F I=1:1:2 ".repeat(n)), format!(" {}W 1", ".".repeat(n)), format!(" {}W 1", ". ".repeat(n)), format!(" {}", "S A=1 ".repeat(n)),
        format!(" S A=$ZFOO{}", same("(", "1", ")")), format!(" O 1:{}", same("(", "1", ")")), format!(" D {}", "A,".repeat(n)),
        format!(" S A=B({}1)", "1,".repeat(n)), format!(" I {}", "0,".repeat(n)), format!(" W {}", "\"".repeat(n)),
    ];
    let run = move || for l in &lines {
        let (r, _) = check_routine(b"T", l.as_bytes());
        print::tree(&r);
        drop(r);
        let _ = (parse_commands(&l.as_bytes()[1..]), parse_expr(&l.as_bytes()[5.min(l.len())..]));
    };
    let stack = if cfg!(debug_assertions) { 8 << 20 } else { 1 << 20 };
    std::thread::Builder::new().stack_size(stack).spawn(run).unwrap().join().unwrap();
}
