//! References to variables: evaluating them, and reading and changing what they point at.

use crate::code::*;
use crate::codes;
use crate::eval::{text, text_rc};
use crate::job::Job;
use crate::stop::{err, Fault, Stop, R};
use crate::vars::Node;
use m_parse::Sym;
use m_value::{subs, Val};
use std::rc::Rc;

/// A global node.
#[derive(Clone, Debug)]
pub struct GLoc {
    pub name: Rc<[u8]>,
    /// The encoded subscripts.
    pub key: Vec<u8>,
    /// Where the last subscript starts in `key`.
    pub last: usize,
    pub null: Null,
}
/// Where the subscripts of a node are empty. Such nodes cannot be used, except to start $ORDER and $QUERY from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Null { No, Last, Before }
impl Null {
    /// One more subscript.
    fn then(self, empty: bool) -> Null {
        match self { Null::No if empty => Null::Last, Null::No => Null::No, _ => Null::Before }
    }
}
impl GLoc {
    pub fn new(name: Rc<[u8]>) -> GLoc { GLoc { name, key: vec![], last: 0, null: Null::No } }
    pub fn push(&mut self, v: &Val) {
        self.last = self.key.len();
        self.null = self.null.then(v.is_empty());
        subs::encode_one(v, &mut self.key);
    }
}

/// A reference whose subscripts have been evaluated.
#[derive(Clone, Debug)]
pub enum Loc {
    L(Sym, Vec<Val>),
    G(GLoc),
    /// `^(...)`: which node it is depends on the last reference at the moment it is used.
    Naked(Vec<Val>),
    S(&'static str, Vec<Val>),
}

pub fn global_name(name: &[u8], key: &[u8]) -> Vec<u8> {
    let mut n = vec![b'^'];
    n.extend_from_slice(name);
    subs::format_name(&n, &decode(key))
}
pub fn decode(mut key: &[u8]) -> Vec<Val> {
    let mut v = vec![];
    while !key.is_empty() {
        let (s, n) = subs::decode_one(key);
        v.push(s);
        key = &key[n.max(1)..];
    }
    v
}
pub fn lock_text(n: &m_store::lock::LockName) -> Vec<u8> {
    if n.global { global_name(&n.name, &n.key) } else { subs::format_name(&n.name, &decode(&n.key)) }
}
/// The value of a stored string. Text that is a small integer becomes one, which saves work later.
pub fn stored(b: Vec<u8>) -> Val {
    if let [c @ b'1'..=b'9', rest @ ..] = b.as_slice() {
        if rest.len() < 17 && rest.iter().all(u8::is_ascii_digit) {
            return Val::Int(rest.iter().fold((*c - b'0') as i64, |n, d| n * 10 + (*d - b'0') as i64));
        }
    }
    if b == b"0" { return Val::Int(0) }
    Val::Str(Rc::from(b))
}

/// Did building this reference fail only because one of its subscripts is a variable without a value, or because a naked
/// reference has nothing to refer to? YottaDB notices that when it uses the reference, not when it evaluates the subscripts.
pub fn unread(v: &VRef, e: &Stop) -> bool {
    let subs = match v { VRef::L(_, s) | VRef::G(GRef::Naked(s) | GRef::Full { subs: s, .. }) => s, _ => return false };
    matches!(e, Stop::Err(f) if f.e.code.num == codes::GVNAKED.num) || subs.iter().any(|x| unread_ex(x, e))
}
/// Is `x` the plain variable whose missing value `e` reports?
pub fn unread_ex(x: &Ex, e: &Stop) -> bool {
    matches!((x, e), (Ex::L(s), Stop::Err(f)) if f.e.code.num == codes::LVUNDEF.num && f.e.args.first().is_some_and(|a| a == m_parse::sym_bytes(*s)))
}

impl Job {
    // ---- global references ----

    /// Evaluates the subscripts and makes this the last reference. The key is built in a used buffer when possible.
    pub fn make_ref(&mut self, r: &GRef) -> R<()> {
        let g = match r {
            GRef::Full { name, subs, env } => {
                for e in env { self.ex(e)?; }
                let mut g = GLoc { key: std::mem::take(&mut self.sv.spare), ..GLoc::new(name.clone()) };
                g.key.clear();
                if let Err(e) = self.push_all(subs, &mut g) { return Err(self.half_ref(r, &[], e)) }
                g
            }
            GRef::Naked(subs) => {
                let v = match self.naked_subs(subs) { Ok(v) => v, Err(e) => return Err(self.half_ref(r, &[], e)) };
                self.naked_loc(&v)?
            }
        };
        self.check_above(&g)?;
        if let Some(old) = self.naked.replace(g) { self.sv.spare = old.key }
        Ok(())
    }
    /// A subscript turned out to be a variable without a value: the reference as far as it got stays the last one.
    #[cold]
    pub fn half(&mut self, v: &VRef, e: Box<Stop>) -> Box<Stop> {
        match v {
            VRef::G(g) => self.half_ref(g, &[], e),
            VRef::Ind(i) if !crate::lower::changes(&i.name) => {
                let Ok(r) = self.ex(&i.name).and_then(|v| self.ref_text(&text_rc(&v))) else { return e };
                match &*r { VRef::G(g) => self.half_ref(g, i.subs.as_deref().unwrap_or(&[]), e), _ => e }
            }
            _ => e,
        }
    }
    #[cold]
    fn half_ref(&mut self, g: &GRef, more: &[Ex], e: Box<Stop>) -> Box<Stop> {
        let (GRef::Full { subs, .. } | GRef::Naked(subs)) = g;
        let all = || subs.iter().chain(more);
        if !all().any(|x| unread_ex(x, &e)) || all().any(crate::lower::changes) { return e }
        let mut k = vec![];
        for x in all() {
            if unread_ex(x, &e) { break }
            match self.ex(x) { Ok(v) => k.push(v), Err(_) => return e }
        }
        self.naked = match g {
            GRef::Full { name, .. } => { let mut g = GLoc::new(name.clone()); k.iter().for_each(|v| g.push(v)); Some(g) }
            GRef::Naked(_) => self.naked_loc(&k).ok().filter(|_| !k.is_empty()),
        };
        // YottaDB forgets that a subscript before the last one was empty: naked references from here on are not refused.
        if let Some(n) = &mut self.naked { if n.null == Null::Before { n.null = Null::No } }
        e
    }
    fn push_all(&mut self, s: &[Ex], g: &mut GLoc) -> R<()> {
        for (i, e) in s.iter().enumerate() {
            let v = match e {
                Ex::Late(_) => {
                    let v = self.subs(s)?;
                    g.key.clear();
                    (g.last, g.null) = (0, Null::No);
                    v.iter().for_each(|v| g.push(v));
                    break;
                }
                e => match self.ex(e) { Ok(v) => v, Err(x) => return self.unset(e, &s[i + 1..], x) },
            };
            g.push(&v)
        }
        if g.key.len() > crate::engine::MAX_KEY || s.len() > 31 { return self.key_too_big(s.len(), &g.key) }
        Ok(())
    }
    #[cold]
    fn key_too_big<T>(&self, n: usize, key: &[u8]) -> R<T> {
        if n > 31 { return err(codes::MAXNRSUBSCRIPTS) }
        let args = [key.len().to_string(), crate::engine::MAX_KEY.to_string(), "DEFAULT".into()].map(String::into_bytes);
        Err(Fault::args(codes::KEY2BIG, args))
    }
    /// A naked reference with nothing to refer to is noticed before its subscripts are read from plain variables.
    fn naked_subs(&mut self, s: &[Ex]) -> R<Vec<Val>> {
        let r = self.subs(s);
        let lost = r.is_err() && !self.naked.as_ref().is_some_and(|n| !n.key.is_empty()) && s.iter().any(|e| matches!(e, Ex::L(_)));
        if lost { for e in s { if !matches!(e, Ex::L(_)) { self.ex(e)?; } } }
        if lost { err(codes::GVNAKED) } else { r }
    }
    /// Where `^(subs)` leads right now.
    fn naked_loc(&self, v: &[Val]) -> R<GLoc> {
        let Some(n) = self.naked.as_ref().filter(|n| !n.key.is_empty()) else { return err(codes::GVNAKED) };
        let null = if n.null == Null::Before { Null::Before } else { Null::No };
        let mut g = GLoc { name: n.name.clone(), key: n.key[..n.last].to_vec(), last: n.last, null };
        for s in v { g.push(s) }
        if g.key.len() > crate::engine::MAX_KEY { return self.key_too_big(0, &g.key) }
        Ok(g)
    }

    /// An empty subscript before the last one is an error as soon as the reference is made.
    #[inline]
    fn check_above(&self, g: &GLoc) -> R<()> { if g.null == Null::Before { self.check_null(g, "") } else { Ok(()) } }
    /// Refuses nodes with empty subscripts, as YottaDB does with its default settings.
    pub fn check_null(&self, g: &GLoc, what: &str) -> R<()> {
        if g.null == Null::No || self.eng.null_subs { return Ok(()) }
        self.null_error(g, if g.null == Null::Before { "Access or update" } else { what })
    }
    #[cold]
    fn null_error(&self, g: &GLoc, what: &str) -> R<()> {
        let mut more = b",%YDB-I-GVIS, \t\tGlobal variable: ".to_vec();
        more.extend(global_name(&g.name, &g.key));
        let e = m_value::MErr { code: codes::NULSUBSC, args: vec![format!("{what} failed because").into_bytes(), self.eng.database_name()] };
        Err(Box::new(crate::stop::Stop::Err(Fault { e, more })))
    }

    /// The value at the last reference.
    pub fn fetch(&mut self) -> R<Val> {
        let n = self.naked.as_ref().expect("make_ref ran");
        self.check_null(n, "$GET()")?;
        match self.store.get(self.id, &n.name, &n.key)? {
            Some(b) => Ok(stored(b)),
            None if self.sv.noundef => Ok(Val::empty()),
            None => Err(self.undef_global()),
        }
    }

    // ---- any reference ----

    /// Evaluates subscripts and indirection, nothing more.
    pub fn loc(&mut self, v: &VRef) -> R<Loc> {
        Ok(match v {
            VRef::L(s, e) if e.is_empty() => Loc::L(*s, vec![]),
            VRef::L(s, e) => Loc::L(*s, self.subs(e)?),
            VRef::G(GRef::Naked(e)) => Loc::Naked(self.naked_subs(e)?),
            VRef::G(GRef::Full { name, subs, env }) => {
                for e in env { self.ex(e)?; }
                let mut g = GLoc::new(name.clone());
                self.push_all(subs, &mut g)?;
                Loc::G(g)
            }
            VRef::Ss(n, e) => Loc::S(n, self.subs(e)?),
            VRef::Ind(i) => self.ind_loc(i)?,
            VRef::Slot(i) => self.early_ref(*i)?,
        })
    }
    /// For looking something up: a local variable that has nothing where an undefined subscript would be needed is searched
    /// no further, so nobody notices that subscript.
    pub fn loc_find(&mut self, v: &VRef) -> R<Loc> {
        match self.loc(v) { Err(e) => self.not_there(v, e), l => l }
    }
    #[cold]
    fn not_there(&mut self, v: &VRef, e: Box<Stop>) -> R<Loc> {
        let VRef::L(s, subs) = v else { return Err(e) };
        if !unread(v, &e) || subs.iter().any(crate::lower::changes) { return Err(e) }
        let mut k = vec![];
        for x in subs {
            if matches!(x, Ex::L(n) if self.vars.get(*n).is_none_or(|c| c.borrow().val.is_none())) { break }
            k.push(self.ex(x)?);
        }
        if self.vars.get(*s).is_some_and(|c| c.borrow().at(&k).is_some_and(|n| n.kids.is_some())) { return Err(e) }
        // The empty subscript stands for "nothing there".
        k.push(Val::empty());
        Ok(Loc::L(*s, k))
    }
    /// `@x` and `@x@(subs)`
    pub fn ind_loc(&mut self, i: &IndRef) -> R<Loc> {
        let v = self.ex(&i.name)?;
        let t = text_rc(&v);
        let known = match &*i.memo.borrow() { Some((k, r)) if *k == t => Some(r.clone()), _ => None };
        let r = match known {
            Some(r) => r,
            None => {
                let r = self.ref_text(&t)?;
                *i.memo.borrow_mut() = Some((t, r.clone()));
                r
            }
        };
        if self.sv.ind_depth > 500 { return err(codes::STACKCRIT) }
        self.sv.ind_depth += 1;
        let l = self.loc(&r);
        self.sv.ind_depth -= 1;
        let mut l = l?;
        let Some(more) = &i.subs else { return Ok(l) };
        let more = self.subs(more)?;
        match &mut l {
            Loc::L(_, s) | Loc::Naked(s) | Loc::S(_, s) => s.extend(more),
            Loc::G(g) => {
                for s in &more { g.push(s) }
                if g.key.len() > crate::engine::MAX_KEY { return self.key_too_big(0, &g.key) }
            }
        }
        if let Loc::L(_, s) = &l { if s.len() > 31 { return err(codes::MAXNRSUBSCRIPTS) } }
        Ok(l)
    }
    /// The variable that an indirection's text names.
    pub fn ref_text(&mut self, t: &Rc<[u8]>) -> R<Rc<VRef>> {
        if let Some(r) = self.refs.get(t) { return Ok(r.clone()) }
        let r = Rc::new(crate::lower::var(&m_parse::parse_var(t)?));
        if self.refs.len() > 20_000 { self.refs.clear() }
        self.refs.insert(t.clone(), r.clone());
        Ok(r)
    }
    /// The moment of use: a naked reference is resolved, and a global becomes the last reference.
    pub fn settle(&mut self, l: Loc) -> R<Loc> {
        let l = self.resolve(l)?;
        if let Loc::G(g) = &l {
            self.check_above(g)?;
            self.naked = Some(g.clone());
        }
        Ok(l)
    }
    /// For $NAME and LOCK, which use the name without referring to the global: only a naked reference is worked out.
    pub fn resolve(&self, l: Loc) -> R<Loc> { Ok(match l { Loc::Naked(v) => Loc::G(self.naked_loc(&v)?), l => l }) }
    pub fn locate(&mut self, v: &VRef) -> R<Loc> { match self.loc(v) { Ok(l) => self.settle(l), Err(e) => Err(self.half(v, e)) } }
    pub fn locate_find(&mut self, v: &VRef) -> R<Loc> { match self.loc_find(v) { Ok(l) => self.settle(l), Err(e) => Err(self.half(v, e)) } }

    pub fn name_of(&self, l: &Loc) -> Vec<u8> {
        match l {
            Loc::L(s, k) => subs::format_name(m_parse::sym_bytes(*s), k),
            Loc::G(g) => global_name(&g.name, &g.key),
            Loc::Naked(_) => vec![],
            Loc::S(n, k) => subs::format_name(format!("^${n}").as_bytes(), k),
        }
    }

    // ---- reading ----

    pub fn peek(&mut self, l: &Loc) -> R<Option<Val>> {
        Ok(match l {
            Loc::L(s, k) => self.vars.get(*s).and_then(|c| c.borrow().at(k).and_then(|n| n.val.clone())),
            Loc::G(g) => { self.check_null(g, "$GET()")?; self.store.get(self.id, &g.name, &g.key)?.map(stored) }
            Loc::Naked(_) => return err(codes::GVNAKED),
            Loc::S(n, k) => self.ssvn_peek(n, k)?,
        })
    }
    pub fn value(&mut self, l: &Loc) -> R<Val> {
        match (self.peek(l)?, l) {
            (Some(v), _) => Ok(v),
            (None, _) if self.sv.noundef => Ok(Val::empty()),
            (None, Loc::L(s, k)) => Err(self.undef_local(*s, k)),
            (None, l) => Err(Fault::with(codes::GVUNDEF, self.name_of(l))),
        }
    }
    pub fn data(&mut self, l: &Loc) -> R<i64> {
        Ok(match l {
            Loc::L(s, k) => self.vars.get(*s).map_or(0, |c| c.borrow().at(k).map_or(0, Node::data)),
            Loc::G(g) => { self.check_null(g, "$DATA()")?; self.store.data(self.id, &g.name, &g.key)? as i64 }
            Loc::Naked(_) => 0,
            Loc::S(n, k) => self.ssvn_data(n, k)?,
        })
    }

    // ---- changing ----

    pub fn put(&mut self, l: &Loc, v: Val) -> R<()> {
        match l {
            Loc::L(s, k) => {
                if k.is_empty() { self.vars.make(*s).borrow_mut().val = Some(v) } else { self.vars.make(*s).borrow_mut().make(k).val = Some(v) }
                Ok(())
            }
            Loc::G(g) => { self.check_null(g, "Update")?; Ok(self.store.set(self.id, &g.name, &g.key, &text(&v))?) }
            Loc::Naked(_) => err(codes::GVNAKED),
            Loc::S(n, k) => self.ssvn_set(n, k, &v),
        }
    }
    pub fn kill(&mut self, l: &Loc, value_only: bool) -> R<()> {
        match l {
            Loc::L(s, k) => {
                if let Some(c) = self.vars.get(*s) {
                    let mut n = c.borrow_mut();
                    if value_only { n.kill_value(k) } else { n.kill(k) }
                }
            }
            Loc::G(g) if value_only => { self.check_null(g, "ZKILL/ZWITHDRAW")?; self.store.kill_node(self.id, &g.name, &g.key)? }
            Loc::G(g) => { self.check_null(g, "KILL")?; self.store.kill(self.id, &g.name, &g.key)? }
            Loc::Naked(_) => return err(codes::GVNAKED),
            Loc::S(n, k) => self.ssvn_kill(n, k)?,
        }
        Ok(())
    }

    // ---- MERGE ----

    pub fn merge(&mut self, to: &VRef, from: &VRef) -> R<()> {
        let to = match self.loc(to) {
            Ok(l) => l,
            Err(e) => { if unread(to, &e) { self.loc(from)?; } return Err(self.half(to, e)) }
        };
        let from = self.locate_find(from)?;
        // Without a source nothing happens and nothing can be wrong with the target, except that it becomes the last reference.
        let to = self.resolve(to)?;
        if let (Loc::G(g), Loc::G(h)) = (&to, &from) {
            self.check_null(g, "$DATA()")?;
            if h.null != Null::No && !self.eng.null_subs { return self.settle(to).map(|_| ()) }
        }
        if self.data(&from)? == 0 { return self.settle(to).map(|_| ()) }
        self.check_overlap(&to, &from)?;
        let to = self.settle(to)?;
        match (&to, &from) {
            (Loc::L(a, x), Loc::L(b, y)) => {
                // The source is copied: both may be parts of the same tree.
                let Some(src) = self.vars.get(*b).and_then(|c| c.borrow().at(y).cloned()).filter(Node::defined) else { return Ok(()) };
                self.vars.make(*a).borrow_mut().make(x).merge(&src);
            }
            (Loc::L(a, x), Loc::G(g)) => {
                let mut src = Node::default();
                self.each_node(g, |k, v| { src.make(k).val = Some(v); Ok(()) })?;
                if src.defined() { self.vars.make(*a).borrow_mut().make(x).merge(&src) }
            }
            (Loc::G(g), Loc::L(b, y)) => {
                let Some(src) = self.vars.get(*b).and_then(|c| c.borrow().at(y).cloned()) else { return Ok(()) };
                let mut all = vec![];
                src.walk(&mut vec![], &mut |k, v| { all.push((k.to_vec(), v.clone())); true });
                for (k, v) in all {
                    let mut to = g.clone();
                    for s in &k {
                        to.push(s);
                        // YottaDB goes down level by level.
                        if to.null != Null::No && s.is_empty() && !self.eng.null_subs { return self.null_error(&to, "MERGE") }
                    }
                    self.check_null(&to, "Update")?;
                    self.set_key(g, &to.key, &text(&v))?;
                }
            }
            (Loc::G(g), Loc::G(h)) => {
                // Neither lies within the other, so nodes can be copied while reading on.
                let (store, id) = (self.store.clone(), self.id);
                let mut long = None;
                self.each_raw(h, |k, v| {
                    let key = [&g.key[..], k].concat();
                    if key.len() > crate::engine::MAX_KEY { long.get_or_insert(key); return Ok(()) }
                    Ok(store.set(id, &g.name, &key, &v)?)
                })?;
                if let Some(k) = long { return self.key_too_big(0, &k) }
            }
            _ => return err(codes::UNIMPLOP),
        }
        Ok(())
    }
    fn set_key(&mut self, g: &GLoc, key: &[u8], v: &[u8]) -> R<()> {
        if key.len() > crate::engine::MAX_KEY { return self.key_too_big(0, key) }
        Ok(self.store.set(self.id, &g.name, key, v)?)
    }
    fn check_overlap(&self, to: &Loc, from: &Loc) -> R<()> {
        let below = |a: &Loc, b: &Loc| match (a, b) {
            (Loc::L(x, k), Loc::L(y, j)) => {
                let one = x == y || matches!((self.vars.get(*x), self.vars.get(*y)), (Some(a), Some(b)) if Rc::ptr_eq(a, b));
                one && k.len() > j.len() && k.starts_with(j)
            }
            (Loc::G(x), Loc::G(y)) => x.name == y.name && x.key.len() > y.key.len() && x.key.starts_with(&y.key),
            _ => false,
        };
        for (a, b) in [(to, from), (from, to)] {
            if below(a, b) { return Err(Fault::args(codes::MERGEDESC, [self.name_of(a), self.name_of(b)])) }
        }
        Ok(())
    }

    /// Every node with a value at and below `g`; keys are relative to it.
    pub fn each_raw(&mut self, g: &GLoc, mut f: impl FnMut(&[u8], Vec<u8>) -> R<()>) -> R<()> {
        if let Some(v) = self.store.get(self.id, &g.name, &g.key)? { f(&[], v)? }
        let mut at = g.key.clone();
        while let Some((k, v)) = self.store.query(self.id, &g.name, &at, false)? {
            if !k.starts_with(&g.key) { break }
            f(&k[g.key.len()..], v)?;
            at = k;
        }
        Ok(())
    }
    pub fn each_node(&mut self, g: &GLoc, mut f: impl FnMut(&[Val], Val) -> R<()>) -> R<()> {
        self.each_raw(g, |k, v| f(&decode(k), stored(v)))
    }
}
