//! Local variables. Every name has a slot, indexed by its symbol number, so no hashing is needed. A slot points to a cell; two
//! slots pointing to the same cell are aliases (parameters by reference).

use m_parse::{sym_bytes, Sym};
use m_value::{Num, Val};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ops::Bound::{Excluded, Unbounded};
use std::rc::Rc;

/// One subscript in its normal form: a string that spells a canonical number is stored as that number.
#[derive(Clone, Debug)]
pub struct Key(Val);

impl Key {
    #[inline]
    pub fn new(v: &Val) -> Key { match v { Val::Int(i) => Key(Val::Int(*i)), v => Key::other(v) } }
    #[inline(never)]
    fn other(v: &Val) -> Key {
        match v {
            Val::Int(_) | Val::Num(_) => Key(v.clone()),
            Val::Str(s) => Key::spelled(s).unwrap_or_else(|| Key(v.clone())),
            // As a subscript a string does not grow any more.
            Val::Buf(s) => Key::spelled(s).unwrap_or_else(|| Key(Val::str(s))),
        }
    }
    /// The number that the text spells, if that is its canonical form.
    fn spelled(s: &[u8]) -> Option<Key> {
        if !matches!(s.first(), Some(b'0'..=b'9' | b'-' | b'.')) { return None }
        Num::parse_canonical(s).map(|n| Key(Val::from(n)))
    }
    pub fn val(&self) -> &Val { &self.0 }
    pub fn into_val(self) -> Val { self.0 }
    fn is_empty(&self) -> bool { self.0.is_empty() }
}
fn num_of(v: &Val) -> Num {
    match v {
        Val::Int(i) => Num::from_i64(*i),
        Val::Num(n) => *n,
        Val::Str(_) | Val::Buf(_) => Num::ZERO,
    }
}
impl Ord for Key {
    /// The empty string, then numbers by value, then other strings by byte.
    #[inline]
    fn cmp(&self, o: &Key) -> Ordering {
        if let (Val::Int(a), Val::Int(b)) = (&self.0, &o.0) { return a.cmp(b) }
        self.cmp_other(o)
    }
}
impl Key {
    #[inline(never)]
    fn cmp_other(&self, o: &Key) -> Ordering {
        match (&self.0, &o.0) {
            (Val::Str(a), Val::Str(b)) => a.cmp(b),
            (Val::Str(a), _) => if a.is_empty() { Ordering::Less } else { Ordering::Greater },
            (_, Val::Str(b)) => if b.is_empty() { Ordering::Greater } else { Ordering::Less },
            (a, b) => num_of(a).cmp(num_of(b)),
        }
    }
}
impl PartialOrd for Key { fn partial_cmp(&self, o: &Key) -> Option<Ordering> { Some(self.cmp(o)) } }
impl PartialEq for Key { fn eq(&self, o: &Key) -> bool { self.cmp(o) == Ordering::Equal } }
impl Eq for Key {}

pub type Kids = BTreeMap<Key, Node>;

/// `kids` is never an empty map, so "has descendants" is `kids.is_some()`.
#[derive(Clone, Default, Debug)]
pub struct Node {
    pub val: Option<Val>,
    pub kids: Option<Box<Kids>>,
}

impl Node {
    pub fn defined(&self) -> bool { self.val.is_some() || self.kids.is_some() }
    pub fn data(&self) -> i64 { self.val.is_some() as i64 + 10 * self.kids.is_some() as i64 }

    pub fn at(&self, subs: &[Val]) -> Option<&Node> {
        let mut n = self;
        for s in subs { n = n.kids.as_ref()?.get(&Key::new(s))? }
        Some(n)
    }
    pub fn at_mut(&mut self, subs: &[Val]) -> Option<&mut Node> {
        let mut n = self;
        for s in subs { n = n.kids.as_mut()?.get_mut(&Key::new(s))? }
        Some(n)
    }
    /// The node, made if it is not there. The caller must give it a value or children.
    pub fn make(&mut self, subs: &[Val]) -> &mut Node {
        let mut n = self;
        for s in subs { n = n.kids.get_or_insert_with(Default::default).entry(Key::new(s)).or_default() }
        n
    }
    /// KILL: the node and all below. Parents left with nothing disappear too.
    pub fn kill(&mut self, subs: &[Val]) { self.prune(subs, |n| *n = Node::default()) }
    /// ZKILL: only the value.
    pub fn kill_value(&mut self, subs: &[Val]) { self.prune(subs, |n| n.val = None) }

    fn prune(&mut self, subs: &[Val], f: impl FnOnce(&mut Node)) {
        let Some((first, rest)) = subs.split_first() else { return f(self) };
        let Some(kids) = self.kids.as_mut() else { return };
        let k = Key::new(first);
        let Some(n) = kids.get_mut(&k) else { return };
        n.prune(rest, f);
        if !n.defined() { kids.remove(&k); }
        if kids.is_empty() { self.kids = None }
    }

    /// $ORDER among this node's children.
    pub fn order(&self, last: &Val, back: bool) -> Option<Val> {
        let kids = self.kids.as_ref()?;
        let k = Key::new(last);
        let r = match (back, k.is_empty()) {
            (false, true) => kids.iter().find(|(k, _)| !k.is_empty()),
            (true, true) => kids.iter().next_back().filter(|(k, _)| !k.is_empty()),
            (false, false) => kids.range((Excluded(k), Unbounded)).next(),
            (true, false) => kids.range((Unbounded, Excluded(k))).next_back().filter(|(k, _)| !k.is_empty()),
        };
        r.map(|(k, _)| k.0.clone())
    }

    /// $QUERY: the subscripts of the next node with a value, after `subs` in full order.
    pub fn query(&self, subs: &[Val], back: bool) -> Option<Vec<Val>> {
        let mut path = vec![];
        let keys: Vec<Key> = subs.iter().map(Key::new).collect();
        let found = if back { self.query_back(&keys, &mut path) } else { self.query_on(&keys, &mut path) };
        found.then(|| path.into_iter().map(|k| k.0).collect())
    }
    fn query_on(&self, subs: &[Key], path: &mut Vec<Key>) -> bool {
        let Some(kids) = self.kids.as_ref() else { return false };
        let Some((first, rest)) = subs.split_first() else { return self.first_below(path) };
        if let Some(n) = kids.get(first) {
            path.push(first.clone());
            if n.query_on(rest, path) { return true }
            path.pop();
        }
        for (k, n) in kids.range::<Key, _>((Excluded(first), Unbounded)) {
            path.push(k.clone());
            if n.val.is_some() || n.first_below(path) { return true }
            path.pop();
        }
        false
    }
    fn first_below(&self, path: &mut Vec<Key>) -> bool {
        for (k, n) in self.kids.iter().flat_map(|m| m.iter()) {
            path.push(k.clone());
            if n.val.is_some() || n.first_below(path) { return true }
            path.pop();
        }
        false
    }
    fn query_back(&self, subs: &[Key], path: &mut Vec<Key>) -> bool {
        let (Some(kids), Some((first, rest))) = (self.kids.as_ref(), subs.split_first()) else { return false };
        if let Some(n) = kids.get(first).filter(|_| !rest.is_empty()) {
            path.push(first.clone());
            if n.query_back(rest, path) { return true }
            if n.val.is_some() { return true }
            path.pop();
        }
        // "" as the last subscript means "after the last", unless that node has a value.
        let to = if first.is_empty() && rest.is_empty() && kids.get(first).is_none_or(|n| n.val.is_none()) { Unbounded } else { Excluded(first) };
        for (k, n) in kids.range::<Key, _>((Unbounded, to)).rev() {
            path.push(k.clone());
            if n.last_below(path) || n.val.is_some() { return true }
            path.pop();
        }
        false
    }
    fn last_below(&self, path: &mut Vec<Key>) -> bool {
        for (k, n) in self.kids.iter().flat_map(|m| m.iter().rev()) {
            path.push(k.clone());
            if n.last_below(path) || n.val.is_some() { return true }
            path.pop();
        }
        false
    }

    /// MERGE of a tree into this one.
    pub fn merge(&mut self, from: &Node) {
        if from.val.is_some() { self.val = from.val.clone() }
        let Some(fk) = &from.kids else { return };
        match &mut self.kids {
            None => self.kids = Some(fk.clone()),
            Some(k) => for (s, n) in fk.iter() { k.entry(s.clone()).or_default().merge(n) },
        }
    }
    /// Calls `f` for every node with a value, in order.
    pub fn walk(&self, path: &mut Vec<Val>, f: &mut dyn FnMut(&[Val], &Val) -> bool) -> bool {
        if let Some(v) = &self.val { if !f(path, v) { return false } }
        for (k, n) in self.kids.iter().flat_map(|m| m.iter()) {
            path.push(k.0.clone());
            let go = n.walk(path, f);
            path.pop();
            if !go { return false }
        }
        true
    }
}

pub type Cell = RefCell<Node>;

#[derive(Clone, Default)]
struct Slot {
    cell: Option<Rc<Cell>>,
    /// Where this name stands in `Vars::live`.
    pos: u32,
}

#[derive(Default)]
pub struct Vars {
    slots: Vec<Slot>,
    /// Names that have a cell (maybe an empty one), in no order.
    live: Vec<Sym>,
}

impl Vars {
    #[inline]
    pub fn get(&self, s: Sym) -> Option<&Rc<Cell>> { self.slots.get(s.0 as usize)?.cell.as_ref() }

    #[inline]
    pub fn make(&mut self, s: Sym) -> &Rc<Cell> {
        let i = s.0 as usize;
        if i >= self.slots.len() || self.slots[i].cell.is_none() { self.bind(s, Some(Rc::default())); }
        self.slots[i].cell.as_ref().unwrap()
    }
    /// Points the name at a cell or at nothing. Returns what it pointed at.
    pub fn bind(&mut self, s: Sym, c: Option<Rc<Cell>>) -> Option<Rc<Cell>> {
        let i = s.0 as usize;
        if i >= self.slots.len() { self.slots.resize(i + 64, Slot::default()) }
        let (had, has) = (self.slots[i].cell.is_some(), c.is_some());
        if has && !had {
            self.slots[i].pos = self.live.len() as u32;
            self.live.push(s);
        } else if had && !has {
            let p = self.slots[i].pos as usize;
            self.live.swap_remove(p);
            if let Some(m) = self.live.get(p) { self.slots[m.0 as usize].pos = p as u32 }
        }
        std::mem::replace(&mut self.slots[i].cell, c)
    }
    pub fn live(&self) -> &[Sym] { &self.live }
    pub fn defined(&self, s: Sym) -> bool { self.get(s).is_some_and(|c| c.borrow().defined()) }

    /// Defined names in order.
    pub fn names(&self) -> Vec<Sym> {
        let mut v: Vec<Sym> = self.live.iter().copied().filter(|s| self.defined(*s)).collect();
        v.sort_by_key(|s| sym_bytes(*s));
        v
    }
    /// $ORDER over names: the nearest defined name after or before `from` (empty: from the end of the list).
    pub fn order_name(&self, from: &[u8], back: bool) -> Option<Sym> {
        let it = self.live.iter().copied().filter(|s| self.defined(*s));
        if back {
            it.filter(|s| from.is_empty() || sym_bytes(*s) < from).max_by_key(|s| sym_bytes(*s))
        } else {
            it.filter(|s| sym_bytes(*s) > from).min_by_key(|s| sym_bytes(*s))
        }
    }
}
