//! Reading globals, and the small pieces of M that FileMan's data are written in.

use crate::text::{Dates, Def};
use m_store::{SRes, Store};
use m_value::subs::{decode_one, encode_one};
use m_value::{Num, Val};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

pub struct Db<'a> {
    store: &'a dyn Store,
    job: u32,
    /// Definitions of the fields that pointers lead to: the same few for every record.
    pub defs: RefCell<HashMap<Vec<u8>, Option<Rc<Def>>>>,
    /// None inside: the database has a format that is not known here.
    pub dates: OnceCell<Option<Dates>>,
}

/// An open reference such as `^DPT(` or `^LAB(60,`, in the store's form.
#[derive(Clone, Debug, PartialEq)]
pub struct Root {
    name: Vec<u8>,
    key: Vec<u8>,
}

impl Root {
    /// Only constants can stand in it: numbers and strings in quotes.
    pub fn parse(t: &[u8]) -> Option<Root> {
        let open = t.iter().position(|c| *c == b'(')?;
        let (name, mut rest) = (t[..open].strip_prefix(b"^")?, &t[open + 1..]);
        let plain = |n: &[u8]| n.first().is_some_and(|c| c.is_ascii_alphabetic() || *c == b'%') && n[1..].iter().all(u8::is_ascii_alphanumeric);
        if !plain(name) { return None }
        let mut key = vec![];
        while !rest.is_empty() {
            let (sub, n) = constant(rest)?;
            encode_one(&sub, &mut key);
            rest = &rest[n..];
            // The last comma may be missing.
            match rest.first() { Some(b',') => rest = &rest[1..], None => {} _ => return None }
        }
        Some(Root { name: name.to_vec(), key })
    }
    /// The name goes without its circumflex.
    pub fn new(name: &[u8], subs: &[&[u8]]) -> Root { Root { name: name.to_vec(), key: vec![] }.at(subs) }
    pub fn at(&self, subs: &[&[u8]]) -> Root {
        let mut key = self.key.clone();
        for s in subs { encode_one(&Val::str(s), &mut key) }
        Root { name: self.name.clone(), key }
    }
}

fn constant(t: &[u8]) -> Option<(Val, usize)> {
    if t[0] != b'"' {
        let n = t.iter().position(|c| *c == b',').unwrap_or(t.len());
        return Some((Num::parse_canonical(&t[..n])?.into(), n));
    }
    let (mut s, mut i) = (vec![], 1);
    loop {
        match (t.get(i)?, t.get(i + 1)) {
            (b'"', Some(b'"')) => { s.push(b'"'); i += 2 }
            (b'"', _) => return Some((Val::str(&s), i + 1)),
            (c, _) => { s.push(*c); i += 1 }
        }
    }
}

impl<'a> Db<'a> {
    pub fn new(store: &'a dyn Store, job: u32) -> Db<'a> { Db { store, job, defs: RefCell::default(), dates: OnceCell::new() } }

    /// `$GET`.
    pub fn get(&self, r: &Root) -> SRes<Vec<u8>> { Ok(self.value(r)?.unwrap_or_default()) }
    pub fn value(&self, r: &Root) -> SRes<Option<Vec<u8>>> { self.store.get(self.job, &r.name, &r.key) }
    /// `$DATA` is not 0.
    pub fn exists(&self, r: &Root) -> SRes<bool> { Ok(self.store.data(self.job, &r.name, &r.key)? != 0) }

    /// Calls `f` with every subscript below `r` that is a number above 0, in order, as text and with its node, until it says
    /// false. FileMan keeps records and fields under such numbers, and its indexes under names, which come after them.
    pub fn numbers<E: From<m_store::StoreErr>>(&self, r: &Root, mut f: impl FnMut(&[u8], Root) -> Result<bool, E>) -> Result<(), E> {
        let mut last = r.at(&[b"0"]).key[r.key.len()..].to_vec();
        while let Some(next) = self.store.order(self.job, &r.name, &r.key, &last, false)? {
            let sub = decode_one(&next).0;
            if sub.as_str().is_some() { break }
            let key = [&r.key[..], &next].concat();
            if !f(&sub.bytes(), Root { name: r.name.clone(), key })? { break }
            last = next;
        }
        Ok(())
    }
}

/// `$PIECE` with one piece.
pub fn piece(t: &[u8], by: u8, n: usize) -> &[u8] {
    if n == 0 { return b"" }
    t.split(|c| *c == by).nth(n - 1).unwrap_or(b"")
}
/// `$EXTRACT`.
pub fn extract(t: &[u8], from: usize, to: usize) -> &[u8] {
    let to = to.min(t.len());
    if from == 0 || from > to { b"" } else { &t[from - 1..to] }
}
/// The number that text is for M: what it begins with, else 0.
pub fn number(t: &[u8]) -> Num { Num::parse_prefix(t).unwrap_or(Num::from_i64(0)) }
pub fn number_text(t: &[u8]) -> Vec<u8> { number(t).to_bytes() }
pub fn truth(t: &[u8]) -> bool { !number(t).is_zero() }
pub fn has(t: &[u8], c: u8) -> bool { t.contains(&c) }
