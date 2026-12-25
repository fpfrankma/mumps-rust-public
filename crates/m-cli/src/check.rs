//! `m --check`: what is wrong in routines, without running them. One line per problem, in the form that editors and build
//! tools understand: FILE:LINE:COLUMN: NAME text. They are the errors that YottaDB's compiler gives, at the same places.
//! With `--leaks` also the variables that a routine changes without NEW (see m-parse's leaks.rs).

use m_parse::leaks::Leak;
use m_parse::Sym;
use std::collections::{HashMap, HashSet};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

/// As much as a job has: an expression may be nested deeply.
const STACK: usize = 64 << 20;

/// The exit code: 0 if there is nothing to report, otherwise 1.
pub fn check(paths: Vec<PathBuf>, leaks: bool) -> Result<i32, String> {
    let mut files = vec![];
    for p in &paths { collect(p, true, &mut files).map_err(|e| format!("{}: {e}", p.display()))? }
    let work = std::thread::Builder::new().stack_size(STACK).spawn(move || all(&files, leaks)).map_err(|e| e.to_string())?;
    match work.join() {
        Ok(Ok(problems)) => Ok((problems > 0) as i32),
        // Whoever read the list has seen enough.
        Ok(Err(e)) if e.kind() == io::ErrorKind::BrokenPipe => Ok(1),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("the check itself failed".into()),
    }
}

/// A file that is named is checked whatever it is called; in folders only `*.m` counts.
fn collect(p: &Path, named: bool, out: &mut Vec<PathBuf>) -> io::Result<()> {
    if std::fs::metadata(p)?.is_dir() {
        let mut inside = std::fs::read_dir(p)?.map(|e| Ok(e?.path())).collect::<io::Result<Vec<_>>>()?;
        inside.sort();
        for i in &inside { collect(i, false, out)? }
    } else if named || p.extension().is_some_and(|x| x == "m") {
        out.push(p.into());
    }
    Ok(())
}

fn all(files: &[PathBuf], leaks: bool) -> io::Result<usize> {
    let read = |f: &PathBuf| {
        let src = std::fs::read(f).map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", f.display())))?;
        let name = f.file_stem().map(|n| n.to_string_lossy().replacen('_', "%", 1)).unwrap_or_default();
        io::Result::Ok((m_run::read(name.as_bytes(), &src), src))
    };
    // Which labels are called from other files must be known before the first file is judged.
    let mut called: HashMap<Sym, HashSet<Option<Sym>>> = HashMap::new();
    if leaks { for f in files { for (r, l) in m_parse::leaks::calls_out(&read(f)?.0.routine) { called.entry(r).or_default().insert(l); } } }
    let nobody = HashSet::new();
    let (mut out, mut problems, mut bad, mut open) = (BufWriter::new(io::stdout().lock()), 0, 0, 0);
    for f in files {
        let (r, src) = read(f)?;
        let found = m_run::problems(&r, &src);
        problems += found.len();
        bad += !found.is_empty() as usize;
        for p in found { writeln!(out, "{}:{}:{}: {} {}", f.display(), p.line, p.column, p.name, p.text)? }
        if !leaks { continue }
        for l in m_parse::leaks::leaks(&r.routine, called.get(&r.routine.name).unwrap_or(&nobody)) {
            open += 1;
            writeln!(out, "{}:{}:{}: NOTNEWED {}", f.display(), l.at.line + 1, l.at.col + 1, said(&l))?;
        }
    }
    out.flush()?;
    eprint!("{} files, {bad} with errors, {problems} errors", files.len());
    eprintln!("{}", if leaks { format!(", {open} variables not NEWed") } else { String::new() });
    Ok(problems + open)
}

fn said(l: &Leak) -> String {
    const MOST: usize = 3;
    let name = |s: Sym| String::from_utf8_lossy(m_parse::sym_bytes(s)).into_owned();
    let mut ways = l.through.iter().take(MOST).map(|s| name(*s)).collect::<Vec<_>>().join(", ");
    if l.through.len() > MOST { ways += &format!(" and {} more", l.through.len() - MOST) }
    format!("{} is changed but never NEWed, so it stays changed for the callers of {ways}", name(l.name))
}
