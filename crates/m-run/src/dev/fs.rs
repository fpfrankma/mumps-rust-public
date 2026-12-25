//! File names: bytes to paths and back, $ZSEARCH and $ZPARSE. Results use "/" on every system.

use super::codes;
use crate::session::Env;
use m_value::{MErr, Res};
use std::path::{Component, Path, PathBuf};

/// A command line for the shell.
pub fn command_text(b: &[u8]) -> std::ffi::OsString {
    #[cfg(unix)]
    { to_path(b).into_os_string() }
    #[cfg(not(unix))]
    { text(b).into() }
}
/// UTF-8, or else Latin-1.
#[cfg(not(unix))]
fn text(b: &[u8]) -> String { String::from_utf8(b.to_vec()).unwrap_or_else(|e| e.as_bytes().iter().map(|c| *c as char).collect()) }

#[cfg(unix)]
pub fn to_path(b: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(b))
}
#[cfg(unix)]
pub fn from_path(p: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    p.as_os_str().as_bytes().to_vec()
}

/// Characters that Windows does not allow in names are stored as Cygwin and WSL store them: in Unicode's private area.
#[cfg(not(unix))]
const PRIVATE: u32 = 0xf000;
#[cfg(not(unix))]
pub fn to_path(b: &[u8]) -> PathBuf {
    let drive = b.len() > 1 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b.get(2), None | Some(b'/' | b'\\'));
    let safe = |(i, c): (usize, char)| match c {
        ':' if drive && i == 1 => c,
        '"' | '*' | ':' | '<' | '>' | '?' | '|' | '\u{1}'..='\u{1f}' => char::from_u32(PRIVATE + c as u32).unwrap_or('_'),
        _ => c,
    };
    PathBuf::from(text(b).char_indices().map(safe).collect::<String>())
}
#[cfg(not(unix))]
pub fn from_path(p: &Path) -> Vec<u8> {
    let plain = |c: char| match c {
        '\\' => '/',
        '\u{f001}'..='\u{f07f}' => char::from_u32(c as u32 - PRIVATE).unwrap_or('_'),
        _ => c,
    };
    p.to_string_lossy().chars().map(plain).collect::<String>().into_bytes()
}

/// `$NAME` at any place becomes the environment variable's value; unknown ones stay.
pub fn expand(b: &[u8], env: &Env) -> Vec<u8> {
    let mut o = vec![];
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'$' {
            let n = b[i + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            if let Some(v) = std::str::from_utf8(&b[i + 1..i + 1 + n]).ok().filter(|s| !s.is_empty()).and_then(|n| env.get(n)) {
                o.extend(from_path(Path::new(&v)));
                i += n + 1;
                continue;
            }
        }
        o.push(b[i]);
        i += 1;
    }
    o
}

/// A full path without `.` and `..`.
pub fn full(dir: &Path, name: &[u8]) -> PathBuf {
    let mut p = PathBuf::new();
    for c in dir.join(to_path(name)).components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => { p.pop(); }
            c => p.push(c),
        }
    }
    p
}

/// A path that was asked for without a drive is given without one.
fn shown(p: &Path, asked: &[u8]) -> Vec<u8> {
    let b = from_path(p);
    if cfg!(windows) && asked.starts_with(b"/") && b.get(1) == Some(&b':') { b[2..].to_vec() } else { b }
}

/// `*` and `?` only.
fn matches(pat: &[u8], s: &[u8]) -> bool {
    let (mut p, mut i, mut star) = (0, 0, None);
    while i < s.len() {
        if p < pat.len() && pat[p] == b'*' {
            star = Some((p, i));
            p += 1;
        } else if p < pat.len() && (pat[p] == b'?' || pat[p] == s[i]) {
            (p, i) = (p + 1, i + 1);
        } else if let Some((sp, si)) = star {
            star = Some((sp, si + 1));
            (p, i) = (sp + 1, si + 1);
        } else {
            return false;
        }
    }
    pat[p..].iter().all(|c| *c == b'*')
}

fn wild(b: &[u8]) -> bool { b.contains(&b'*') || b.contains(&b'?') }

/// Every existing file that fits the pattern, in the order of their bytes.
fn find(dir: &Path, pat: &[u8]) -> Vec<Vec<u8>> {
    if pat.is_empty() { return vec![] }
    let abs = full(dir, pat);
    let mut found = vec![PathBuf::new()];
    for c in abs.components() {
        let name = from_path(Path::new(c.as_os_str()));
        let mut next = vec![];
        for d in found {
            if !wild(&name) || !matches!(c, Component::Normal(_)) { next.push(d.join(c.as_os_str())); continue }
            let Ok(l) = std::fs::read_dir(&d) else { continue };
            let mut names: Vec<_> = l.flatten().map(|e| e.file_name()).filter(|n| matches(&name, &from_path(Path::new(n)))).collect();
            names.sort_by_key(|n| from_path(Path::new(n)));
            next.extend(names.into_iter().map(|n| d.join(n)));
        }
        found = next;
    }
    found.iter().filter(|p| p.symlink_metadata().is_ok()).map(|p| shown(p, pat)).collect()
}

/// $ZSEARCH's memory: each stream remembers its pattern and what is left to give.
#[derive(Default)]
pub struct Searches(std::collections::HashMap<i64, (Vec<u8>, std::collections::VecDeque<Vec<u8>>)>);

impl Searches {
    pub fn next(&mut self, env: &Env, dir: &Path, pat: &[u8], stream: i64) -> Res<Vec<u8>> {
        if !(-1..=255).contains(&stream) { return Err(MErr::new(codes::ZSRCHSTRMCT)) }
        let pat = expand(pat, env);
        if stream == -1 { return Ok(find(dir, &pat).into_iter().next().unwrap_or_default()) }
        let s = self.0.entry(stream).or_default();
        if s.0 != pat || s.1.is_empty() { *s = (pat.clone(), find(dir, &pat).into()); if s.1.is_empty() { s.0.clear() } else { s.1.push_back(vec![]) } }
        Ok(s.1.pop_front().unwrap_or_default())
    }
}

/// Directory with its last "/", name, type with its ".".
fn split(b: &[u8]) -> [Vec<u8>; 3] {
    let cut = b.iter().rposition(|c| *c == b'/').map_or(0, |i| i + 1);
    let (d, n) = b.split_at(cut);
    if matches!(n, b"." | b"..") { return [b.to_vec(), vec![], vec![]] }
    let dot = n.iter().rposition(|c| *c == b'.').filter(|i| *i > 0).unwrap_or(n.len());
    [d.to_vec(), n[..dot].to_vec(), n[dot..].to_vec()]
}

/// $ZPARSE(file, field, default1, default2, type)
pub fn zparse(env: &Env, dir: &Path, args: [&[u8]; 5]) -> Res<Vec<u8>> {
    const FIELDS: [&str; 6] = ["DIRECTORY", "NAME", "TYPE", "VERSION", "NODE", "DEVICE"];
    let field = args[1].to_ascii_uppercase();
    let field = if field.is_empty() { None } else {
        Some(*FIELDS.iter().find(|f| f.as_bytes().starts_with(&field)).ok_or(MErr::with(codes::ZPARSFLDBAD, args[1]))?)
    };
    let how = args[4].to_ascii_uppercase();
    if !matches!(how.as_slice(), b"" | b"SYNTAX_ONLY" | b"NO_CONCEAL") { return Err(MErr::with(codes::ZPARSETYPE, args[4])) }
    let mut parts = split(&expand(args[0], env));
    // The second default counts only next to a first one.
    let defaults = if args[2].is_empty() { vec![] } else { vec![args[2], args[3]] };
    for d in defaults {
        for (have, other) in parts.iter_mut().zip(split(&expand(d, env))) { if have.is_empty() { *have = other } }
    }
    let folder = full(dir, if parts[0].is_empty() { b"." } else { &parts[0] });
    if how != b"SYNTAX_ONLY" && !folder.is_dir() { return Ok(vec![]) }
    let mut d = shown(&folder, &parts[0]);
    if d.last() != Some(&b'/') { d.push(b'/') }
    Ok(match field {
        Some("DIRECTORY") => d,
        Some("NAME") => parts[1].clone(),
        Some("TYPE") => parts[2].clone(),
        _ => [&d[..], &parts[1], &parts[2]].concat(),
    })
}
