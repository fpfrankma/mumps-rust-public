//! What YottaDB evaluates ahead of its turn. Behind the left side of the first AND or OR of an expression it runs all
//! that stops early must not skip: every later $SELECT, every indirection, and the subscripts of every global reference.
//! A program notices when a function call in between changes what they use. Only expressions with such a call are
//! rearranged from the start. The last reference then goes back, whatever the functions have done to it: where something
//! early is used, to what it was behind that; at the end of an argument or a subscript with a call in it, and at the end of
//! the expression, to what it was behind the last thing that was early. This is odd behavior, but our aim is to do what
//! YottaDB does. For the others the order shows only after an error, in which error it is and in the last
//! reference: they run as written, and once more in YottaDB's order if they fail.

use crate::code::*;
use crate::job::Naked;

/// Something evaluated early into a numbered slot.
#[derive(Debug)]
pub enum Early {
    Val(Ex),
    Ref(VRef),
}

/// What became of it.
#[derive(Clone, Default)]
pub enum Slot {
    #[default]
    Empty,
    /// A value, and what the last reference was then. The flag tells an indirection from a $SELECT.
    Val(m_value::Val, Option<Naked>, bool),
    Ref(crate::refs::Loc),
}

/// What an expression needs.
pub enum Plan { AsWritten, Rearranged, RearrangedAfterError }
pub fn plan(e: &Ex) -> Plan {
    if !has_logic(e) { return Plan::AsWritten }
    match kind(e) { Kind::Plain => Plan::AsWritten, Kind::Pure => Plan::RearrangedAfterError, Kind::Changes => Plan::Rearranged }
}
pub fn rearrange(e: &mut Ex) {
    let n = move_early(e);
    if n == 0 { return }
    let body = std::mem::replace(e, Ex::Slot(0));
    *e = Ex::Scope(n, Box::new(body));
}
/// Puts what comes early where it belongs. Returns how many slots that takes.
fn move_early(e: &mut Ex) -> usize {
    let mut w = Walk { on: false, items: vec![] };
    w.operand(e);
    let n = w.items.len();
    if let Some(early) = first(e) { *early = w.items.into() }
    n
}
/// The parts of a concatenation that WRITE writes one by one: they belong to one expression, so what comes early in a later
/// one is done before the first is written. Nothing if there is no such thing.
pub fn together(parts: Vec<Ex>) -> Option<(usize, Box<[Ex]>)> {
    let mut all = Ex::Cat(parts.into());
    let n = if has_logic(&all) { move_early(&mut all) } else { 0 };
    match all { Ex::Cat(parts) if n > 0 => Some((n, parts)), _ => None }
}

#[derive(PartialEq, PartialOrd)]
enum Kind { Plain, Pure, Changes }
/// Does evaluating it have an effect that must not happen twice, does it refer to globals, or neither?
fn kind(e: &Ex) -> Kind {
    let most = |v: &mut dyn Iterator<Item = Kind>| v.fold(Kind::Plain, |a, b| if b > a { b } else { a });
    let all = |v: &[Ex]| most(&mut v.iter().map(kind));
    match e {
        Ex::Extrinsic(_) | Ex::External(_) | Ex::Ind(_) | Ex::Scope(..) | Ex::Called(_) => Kind::Changes,
        Ex::G(g) => match &**g { GRef::Naked(_) => Kind::Changes, GRef::Full { subs, .. } => most(&mut [Kind::Pure, all(subs)].into_iter()) },
        Ex::Fn(f, a) | Ex::FnLate(f, a) => {
            let own = if changes_twice(*f) { Kind::Changes } else { Kind::Plain };
            most(&mut a.iter().map(|a| match a {
                Fa::Omit => Kind::Plain,
                Fa::E(e) => kind(e),
                Fa::V(VRef::L(_, s) | VRef::Ss(_, s)) => all(s),
                Fa::V(VRef::G(GRef::Full { subs, .. })) => most(&mut [Kind::Pure, all(subs)].into_iter()),
                Fa::V(_) => Kind::Changes,
            }).chain([own]))
        }
        Ex::Select(v) => most(&mut v.iter().flat_map(|(a, b)| [Kind::Pure, kind(a), kind(b)])),
        Ex::L1(_, e) | Ex::Late(e) | Ex::Not(e) | Ex::Plus(e) | Ex::Minus(e) => kind(e),
        Ex::LN(_, v) | Ex::Cat(v) | Ex::CatLate(v) | Ex::Ss(_, v) => all(v),
        Ex::Bin(_, p) | Ex::BinLate(_, p) | Ex::Logic { ab: p, .. } => most(&mut [kind(&p.0), kind(&p.1)].into_iter()),
        Ex::Match(p, _) => match &p.1 { PatIr::Ind(_) => Kind::Changes, _ => kind(&p.0) },
        Ex::Retry(p) => kind(&p.0),
        _ => Kind::Plain,
    }
}
fn changes_twice(f: F) -> bool {
    matches!(f, F::Increment | F::ZIncrement | F::Random | F::View | F::ZSearch | F::ZSigproc | F::ZSocket | F::ZSyslog | F::ZJobexam | F::ZAhandle)
}

#[inline]
fn has_logic(e: &Ex) -> bool {
    match e {
        Ex::Logic { .. } => true,
        Ex::Bin(_, p) | Ex::BinLate(_, p) => has_logic(&p.0) || has_logic(&p.1),
        Ex::Cat(v) | Ex::CatLate(v) => v.iter().any(has_logic),
        Ex::Not(e) | Ex::Plus(e) | Ex::Minus(e) => has_logic(e),
        Ex::Match(p, _) => has_logic(&p.0),
        _ => false,
    }
}
/// The list of the AND or OR that comes first when the expression runs.
fn first(e: &mut Ex) -> Option<&mut Box<[Early]>> {
    match e {
        Ex::Logic { ab, early, .. } => if has_logic(&ab.0) { first(&mut ab.0) } else { Some(early) },
        Ex::Bin(_, p) | Ex::BinLate(_, p) => if has_logic(&p.0) { first(&mut p.0) } else { first(&mut p.1) },
        Ex::Cat(v) | Ex::CatLate(v) => v.iter_mut().find(|e| has_logic(e)).and_then(first),
        Ex::Not(e) | Ex::Plus(e) | Ex::Minus(e) => first(e),
        Ex::Match(p, _) => first(&mut p.0),
        _ => None,
    }
}

struct Walk { on: bool, items: Vec<Early> }
impl Walk {
    /// Up to the first AND or OR only operands are followed: arguments and subscripts are expressions of their own.
    fn operand(&mut self, e: &mut Ex) {
        if self.on { return self.collect(e) }
        match e {
            Ex::Logic { ab, .. } => { self.operand(&mut ab.0); self.on = true; self.collect(&mut ab.1) }
            Ex::Bin(_, p) | Ex::BinLate(_, p) => { self.operand(&mut p.0); self.operand(&mut p.1) }
            Ex::Cat(v) | Ex::CatLate(v) => v.iter_mut().for_each(|e| self.operand(e)),
            Ex::Not(e) | Ex::Plus(e) | Ex::Minus(e) => self.operand(e),
            Ex::Match(p, _) => { self.operand(&mut p.0); if self.on { self.pattern(&mut p.1) } }
            _ => {}
        }
    }
    fn collect(&mut self, e: &mut Ex) {
        match e {
            Ex::Select(_) | Ex::Ind(_) => self.value(e),
            Ex::Retry(p) => self.collect(&mut p.0),
            Ex::Fn(_, a) | Ex::FnLate(_, a) if matches!(a.first(), Some(Fa::V(VRef::Ind(_)))) => self.value(e),
            Ex::Fn(f, a) | Ex::FnLate(f, a) => {
                let name = *f == F::Name;
                a.iter_mut().for_each(|a| match a { Fa::E(e) => self.argument(e), Fa::V(v) => self.var(v, name), Fa::Omit => {} })
            }
            Ex::G(g) => {
                let (GRef::Full { subs, .. } | GRef::Naked(subs)) = &mut **g;
                self.all(subs);
                let g = std::mem::replace(&mut **g, GRef::Naked(Box::new([])));
                self.items.push(Early::Ref(VRef::G(g)));
                *e = Ex::GSlot(self.items.len() - 1);
            }
            Ex::L1(_, e) => self.argument(e),
            Ex::Late(e) | Ex::Not(e) | Ex::Plus(e) | Ex::Minus(e) => self.collect(e),
            Ex::LN(_, v) | Ex::Ss(_, v) => self.all(v),
            Ex::Cat(v) | Ex::CatLate(v) => v.iter_mut().for_each(|e| self.collect(e)),
            Ex::Bin(_, p) | Ex::BinLate(_, p) | Ex::Logic { ab: p, .. } => { self.collect(&mut p.0); self.collect(&mut p.1) }
            Ex::Match(p, _) => { self.collect(&mut p.0); self.pattern(&mut p.1) }
            Ex::Extrinsic(c) => c.args.iter_mut().flatten().for_each(|a| if let Act::Val(e) | Act::RefInd(e) = a { self.argument(e) }),
            _ => {}
        }
    }
    fn all(&mut self, v: &mut [Ex]) { v.iter_mut().for_each(|e| self.argument(e)) }
    /// An argument or a subscript.
    fn argument(&mut self, e: &mut Ex) {
        let calls = crate::lower::changes(e);
        self.collect(e);
        if !calls || self.items.is_empty() { return }
        let body = std::mem::replace(e, Ex::Slot(0));
        *e = Ex::Back(self.items.len() - 1, Box::new(body));
    }
    fn var(&mut self, v: &mut VRef, name_only: bool) {
        let (VRef::L(_, s) | VRef::Ss(_, s) | VRef::G(GRef::Full { subs: s, .. } | GRef::Naked(s))) = v else { return };
        self.all(s);
        if name_only || !matches!(v, VRef::G(_)) { return }
        let slot = VRef::Slot(self.items.len());
        self.items.push(Early::Ref(std::mem::replace(v, slot)));
    }
    fn pattern(&mut self, p: &mut PatIr) { if let PatIr::Ind(e) = p { self.value(e) } }
    fn value(&mut self, e: &mut Ex) {
        let slot = Ex::Slot(self.items.len());
        self.items.push(Early::Val(std::mem::replace(e, slot)));
    }
}
