//! Looks at what the parser makes of M source.
//!
//! mparse FILE...        every problem, as YottaDB's compiler would list it: file, line, column (from 1), error
//! mparse --tree FILE    the syntax tree, one line per source line
//! mparse --x TEXT       the tree of commands as XECUTE would read them
//! mparse --each FILE    every line of FILE on its own: a line of `column:ERROR` for each (`-` when all is well)
//! mparse --tsv FOLDER   the problems of every .m file below FOLDER, and on stderr the counts and the speed

use m_parse::{check_routine, parse_commands, parse_routine, print, Problem};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn main() {
    // The parser needs little stack, but a debug build of a deep tree is happier with more than Windows' 1 MB.
    let run = std::thread::Builder::new().stack_size(64 << 20).spawn(start);
    if let Err(e) = run.map(|t| t.join()) { eprintln!("{e}") }
}

fn start() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = args.first().map(String::as_str).unwrap_or("");
    match flag {
        "--tree" => for f in &args[1..] { print!("{}", print::tree(&parse_routine(&stem(Path::new(f)), &read(Path::new(f))))) },
        "--x" => match parse_commands(args.get(1).map_or(&b""[..], |s| s.as_bytes())) {
            Ok(c) => for c in c.iter() { println!("{}", print::cmd(c)) },
            Err(e) => println!("{}", e.code.name),
        },
        "--each" => each(&read(Path::new(&args[1]))),
        "--tsv" => folder(Path::new(&args[1])),
        "" => eprintln!("mparse [--tree | --x | --each | --tsv] FILE"),
        _ => for f in &args {
            let f = Path::new(f);
            for p in check_routine(&stem(f), &read(f)).1 { println!("{}\t{}", f.display(), row(&p)) }
        },
    }
}

fn read(f: &Path) -> Vec<u8> {
    std::fs::read(f).unwrap_or_else(|e| { eprintln!("{}: {e}", f.display()); vec![] })
}
/// The routine's name: `_ABC.m` holds %ABC.
fn stem(f: &Path) -> Vec<u8> {
    let s = f.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
    match s.strip_prefix('_') { Some(rest) => format!("%{rest}").into_bytes(), None => s.into_bytes() }
}
fn row(p: &Problem) -> String { format!("{}\t{}\t{}", p.line + 1, p.at + 1, p.code.name) }

fn each(text: &[u8]) {
    for l in text.strip_suffix(b"\n").unwrap_or(text).split(|c| *c == b'\n') {
        let v: Vec<String> = check_routine(b"T", l).1.iter().map(|p| format!("{}:{}", p.at + 1, p.code.name)).collect();
        println!("{}", if v.is_empty() { "-".to_string() } else { v.join(" ") });
    }
}

fn folder(top: &Path) {
    let mut files = vec![];
    collect(top, &mut files);
    files.sort();
    let sources: Vec<(Vec<u8>, Vec<u8>)> = files.iter().map(|f| (stem(f), read(f))).collect();
    let (mut lines, bytes) = (0, sources.iter().map(|s| s.1.len()).sum::<usize>());
    // Speed is that of parse_routine; the reports below take a second pass.
    let t = Instant::now();
    for (name, src) in &sources { lines += parse_routine(name, src).lines.len() }
    let took = t.elapsed().as_secs_f64();
    let (mut bad_files, mut bad_lines, mut out) = (0, 0, String::new());
    for (f, (name, src)) in files.iter().zip(&sources) {
        let found = check_routine(name, src).1;
        bad_files += !found.is_empty() as usize;
        let mut last = usize::MAX;
        for p in &found {
            bad_lines += (p.line != last) as usize;
            last = p.line;
            out += &format!("{}\t{}\n", f.strip_prefix(top).unwrap_or(f).display().to_string().replace('\\', "/"), row(p));
        }
    }
    print!("{out}");
    eprintln!("{} files, {bad_files} with an error; {lines} lines, {bad_lines} with an error", files.len());
    eprintln!("{took:.2} s, {:.0} lines/s, {:.0} MB/s", lines as f64 / took, bytes as f64 / took / 1e6);
}
fn collect(d: &Path, out: &mut Vec<PathBuf>) {
    let Ok(dir) = std::fs::read_dir(d) else { return };
    for e in dir.flatten() {
        let p = e.path();
        if p.is_dir() { collect(&p, out) } else if p.extension().is_some_and(|x| x == "m") { out.push(p) }
    }
}
