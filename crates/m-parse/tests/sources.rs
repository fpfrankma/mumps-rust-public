//! VistA, line by line against YottaDB's compiler. Skipped where the sources are not there: they
//! are not part of this repository. `tools/ydb_compile.py` made the lists: file, line, column, severity, error. YottaDB's
//! warnings do not count, but for INVCMD, which it raises when the line runs.

use m_parse::check_routine;
use std::collections::BTreeMap;
use std::path::Path;

/// How often each message comes: file, line, column, error. The names of the files are unique.
type Rows = BTreeMap<(String, usize, usize, String), usize>;

/// YottaDB gives no place for a missing label.
fn add(out: &mut Rows, file: &str, line: usize, col: usize, code: &str) {
    let (line, col) = if code == "LABELMISSING" { (0, 0) } else { (line, col) };
    *out.entry((file.into(), line, col, code.into())).or_default() += 1;
}

fn walk(d: &Path, out: &mut Rows, files: &mut usize) {
    for e in std::fs::read_dir(d).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, out, files); continue }
        if p.extension().is_none_or(|x| x != "m") { continue }
        *files += 1;
        let name = p.file_name().unwrap().to_string_lossy();
        for x in check_routine(b"T", &std::fs::read(&p).unwrap()).1 { add(out, &name, x.line + 1, x.at + 1, x.code.name) }
    }
}
fn compare(sources: &str, saved: &str, want_files: usize) {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(sources);
    if !top.is_dir() { return eprintln!("no {sources}: skipped") }
    let (mut ours, mut ydb, mut files) = (Rows::new(), Rows::new(), 0);
    walk(&top, &mut ours, &mut files);
    for l in saved.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c[3] == "E" || c[4] == "INVCMD" { add(&mut ydb, c[0], c[1].parse().unwrap(), c[2].parse().unwrap(), c[4]) }
    }
    assert_eq!(files, want_files);
    println!("{} messages from YottaDB, {} from us", ydb.values().sum::<usize>(), ours.values().sum::<usize>());
    let show = |a: &Rows, b: &Rows| a.iter().filter(|(k, n)| b.get(k) != Some(n)).take(20).map(|r| format!("{r:?}\n")).collect::<String>();
    assert!(ours == ydb, "only YottaDB:\n{}only we:\n{}", show(&ydb, &ours), show(&ours, &ydb));
}

/// Four million lines: seconds in a release build, a minute or more in a debug one.
#[test]
#[ignore]
fn vista() { compare("reference/vista-code/Packages", include_str!("data/vista-ydb.tsv"), 36_070) }
