//! Names as small numbers, shared by all threads. Lookups go through a per-thread cache, so the lock is taken once per
//! new name and thread. Names are never freed: a program has a bounded number of them.

use crate::ast::Sym;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Mutex;

/// FNV-1a: names are short, and nobody can attack this table from outside.
pub(crate) struct Fnv(u64);
impl Default for Fnv { fn default() -> Fnv { Fnv(0xcbf29ce484222325) } }
impl Hasher for Fnv {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, b: &[u8]) { for &c in b { self.0 = (self.0 ^ c as u64).wrapping_mul(0x100000001b3); } }
}
type Map = HashMap<&'static [u8], Sym, BuildHasherDefault<Fnv>>;

#[derive(Default)]
struct Table { ids: Map, names: Vec<&'static [u8]> }

static ALL: Mutex<Option<Table>> = Mutex::new(None);
thread_local! { static MINE: RefCell<Table> = RefCell::new(Table::default()); }

/// Only this many bytes of a name count.
pub const NAME_MAX: usize = 31;

pub fn intern(name: &[u8]) -> Sym {
    let name = &name[..name.len().min(NAME_MAX)];
    MINE.with(|m| {
        if let Some(&s) = m.borrow().ids.get(name) { return s; }
        let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
        let t = all.get_or_insert_with(Table::default);
        let (text, s) = match t.ids.get_key_value(name) {
            Some((&k, &s)) => (k, s),
            None => {
                let k: &'static [u8] = Box::leak(name.to_vec().into_boxed_slice());
                let s = Sym(t.names.len() as u32);
                t.names.push(k);
                t.ids.insert(k, s);
                (k, s)
            }
        };
        m.borrow_mut().ids.insert(text, s);
        s
    })
}

pub fn sym_bytes(s: Sym) -> &'static [u8] {
    let i = s.0 as usize;
    MINE.with(|m| {
        if let Some(&n) = m.borrow().names.get(i) { return n; }
        let all = ALL.lock().unwrap_or_else(|e| e.into_inner());
        let Some(t) = all.as_ref() else { return &b""[..] };
        let mut mine = m.borrow_mut();
        let have = mine.names.len();
        mine.names.extend_from_slice(&t.names[have.min(t.names.len())..]);
        mine.names.get(i).copied().unwrap_or(b"")
    })
}
