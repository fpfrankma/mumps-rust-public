//! Structured system variables: `^$GLOBAL`, `^$ROUTINE`, `^$JOB`, `^$LOCK`, `^$SYSTEM`, `^$CHARACTER`.
//!
//! YottaDB does not have them: every use is a syntax error there. What is here follows the 1995 standard, read-only.

use crate::codes;
use crate::eval::text;
use crate::job::Job;
use crate::stop::{err, R};
use m_value::Val;

/// The first-level names of one of them, in order, and what each node holds.
type Table = Vec<(Val, Option<Val>)>;

fn s(b: &[u8]) -> Val { Val::str(b) }

impl Job {
    fn ssvn(&mut self, n: &str) -> R<Table> {
        let mut t: Table = match n {
            "GLOBAL" => {
                let (mut t, mut at) = (vec![], vec![]);
                while let Some(g) = self.store.order_name(self.id, &at, false)? {
                    t.push((s(&[b"^", &g[..]].concat()), None));
                    at = g;
                }
                t
            }
            "ROUTINE" => {
                let mut names: Vec<Vec<u8>> = vec![];
                for d in &self.sv.dirs {
                    let Ok(files) = std::fs::read_dir(self.dev.dir.join(d)) else { continue };
                    for f in files.flatten() {
                        let f = f.file_name().to_string_lossy().into_owned();
                        if let Some(b) = f.strip_suffix(".m") { names.push(b.replacen('_', "%", b.starts_with('_') as usize).into_bytes()) }
                    }
                }
                names.sort();
                names.dedup();
                names.iter().map(|n| (s(n), None)).collect()
            }
            "JOB" => crate::engine::lock(&self.eng.jobs).keys().map(|j| (Val::Int(*j as i64), None)).collect(),
            "LOCK" => self.eng.locks.list().iter().map(|(n, job, _)| (s(&crate::refs::lock_text(n)), Some(Val::Int(*job as i64)))).collect(),
            "SYSTEM" => vec![(self.special(crate::code::Sv::System)?, None)],
            "CHARACTER" => vec![(s(b"M"), None)],
            _ => vec![],
        };
        t.sort_by(|a, b| m_value::subs::collate(&a.0, &b.0));
        Ok(t)
    }

    pub fn ssvn_peek(&mut self, n: &str, k: &[Val]) -> R<Option<Val>> {
        let Some(first) = k.first() else { return Ok(None) };
        let hit = self.ssvn(n)?.into_iter().find(|r| r.0 == *first);
        let Some((_, v)) = hit else { return Ok(None) };
        let word = k.get(1).map(|w| text(w).to_ascii_uppercase());
        Ok(match (n, word.as_deref()) {
            (_, None) => v,
            ("GLOBAL" | "ROUTINE" | "JOB" | "SYSTEM", Some(b"CHARACTER")) => Some(s(b"M")),
            ("JOB", Some(b"$IO")) if *first == Val::Int(self.id as i64) => Some(s(&self.dev.io())),
            _ => None,
        })
    }
    pub fn ssvn_get(&mut self, n: &str, k: &[Val]) -> R<Val> {
        match self.ssvn_peek(n, k)? { Some(v) => Ok(v), None => Err(crate::stop::Fault::with(codes::GVUNDEF, m_value::subs::format_name(format!("^${n}").as_bytes(), k))) }
    }
    pub fn ssvn_data(&mut self, n: &str, k: &[Val]) -> R<i64> {
        let t = self.ssvn(n)?;
        Ok(match k {
            [] => if t.is_empty() { 0 } else { 10 },
            [a] => t.iter().find(|r| r.0 == *a).map_or(0, |r| if r.1.is_some() { 1 } else { 10 }),
            _ => self.ssvn_peek(n, k)?.is_some() as i64,
        })
    }
    pub fn ssvn_order(&mut self, n: &str, k: &[Val], back: bool) -> R<Option<Val>> {
        let [at] = k else { return Ok(None) };
        let after = |a: &Val, b: &Val| m_value::subs::sorts_after(a, b);
        let t = self.ssvn(n)?;
        Ok(if back { t.iter().rev().find(|r| at.is_empty() || after(at, &r.0)) } else { t.iter().find(|r| at.is_empty() || after(&r.0, at)) }.map(|r| r.0.clone()))
    }
    pub fn ssvn_set(&mut self, _n: &str, _k: &[Val], _v: &Val) -> R<()> { err(codes::UNIMPLOP) }
    pub fn ssvn_kill(&mut self, _n: &str, _k: &[Val]) -> R<()> { err(codes::UNIMPLOP) }
}
