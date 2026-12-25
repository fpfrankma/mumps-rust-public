//! Expressions.

use crate::code::*;
use crate::codes;
use crate::job::Job;
use crate::order::{Early, Slot};
use crate::refs::Loc;
use crate::stop::{err, Fault, Stop, R};
use m_parse::{BinOp, Sym};
use m_value::{subs, Val};
use std::rc::Rc;

/// Integers below this have at most 18 digits, so sums and products of them that stay below it are exact.
pub const SMALL: u64 = 1_000_000_000_000_000_000;
pub const MAX_STRING: usize = 1_048_576;

/// The text of a value without an allocation for strings and integers.
pub enum Text<'a> { S(&'a [u8]), B([u8; 20], u8), V(Vec<u8>) }
impl std::ops::Deref for Text<'_> {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        match self { Text::S(s) => s, Text::B(b, at) => &b[*at as usize..], Text::V(v) => v }
    }
}
#[inline]
pub fn text(v: &Val) -> Text<'_> {
    match v {
        Val::Str(s) => Text::S(s),
        Val::Buf(s) => Text::S(s),
        Val::Int(i) => {
            let (mut b, mut at, mut n) = ([0u8; 20], 20, i.unsigned_abs());
            loop {
                at -= 1;
                b[at] = b'0' + (n % 10) as u8;
                n /= 10;
                if n == 0 { break }
            }
            if *i < 0 { at -= 1; b[at] = b'-' }
            Text::B(b, at as u8)
        }
        v => Text::V(v.bytes().into_owned()),
    }
}
pub fn text_rc(v: &Val) -> Rc<[u8]> {
    match v { Val::Str(s) => s.clone(), v => Rc::from(&*text(v)) }
}

pub fn plus(v: &Val) -> R<Val> { Ok(v.plus()?) }
#[inline]
pub fn add(a: &Val, b: &Val) -> R<Val> { Ok(a.add(b)?) }
fn int_div(a: &Val, b: &Val) -> R<Val> {
    match (a, b) {
        (Val::Int(x), Val::Int(y)) if *y != 0 => Ok(Val::Int(x / y)),
        _ => Ok(a.int_div(b)?),
    }
}
/// The result has the sign of the divisor.
fn modulo(a: &Val, b: &Val) -> R<Val> {
    if let (Val::Int(x), Val::Int(y)) = (a, b) {
        if *y != 0 {
            let r = x % y;
            return Ok(Val::Int(if r != 0 && (r < 0) != (*y < 0) { r + y } else { r }));
        }
    }
    Ok(a.modulo(b)?)
}
fn div(a: &Val, b: &Val) -> R<Val> {
    match (a, b) {
        (Val::Int(x), Val::Int(y)) if *y != 0 && x % y == 0 => Ok(Val::Int(x / y)),
        _ => Ok(a.div(b)?),
    }
}
fn contains(a: &[u8], b: &[u8]) -> bool { b.is_empty() || find(a, b, 0).is_some() }
/// Where `b` starts in `a`, from `at` on.
pub fn find(a: &[u8], b: &[u8], at: usize) -> Option<usize> {
    let (Some(first), true) = (b.first(), a.len() >= b.len()) else { return None };
    let last = a.len() - b.len();
    let mut i = at;
    while i <= last {
        i += a[i..=last].iter().position(|c| c == first)?;
        if a[i..].starts_with(b) { return Some(i) }
        i += 1;
    }
    None
}

/// Every operator except AND, OR and concatenation.
pub fn binary(op: BinOp, a: &Val, b: &Val) -> R<Val> {
    use BinOp::*;
    Ok(match op {
        Add => add(a, b)?,
        Sub => a.sub(b)?,
        Mul => a.mul(b)?,
        Div => div(a, b)?,
        IntDiv => int_div(a, b)?,
        Mod => modulo(a, b)?,
        Pow => a.pow(b)?,
        op => Val::bool(relation(op, a, b)?),
    })
}
fn relation(op: BinOp, a: &Val, b: &Val) -> R<bool> {
    use BinOp::*;
    Ok(match op {
        Eq => a == b,
        NotEq => a != b,
        Lt => a.cmp_num(b)?.is_lt(),
        NotLt => !a.cmp_num(b)?.is_lt(),
        Gt => a.cmp_num(b)?.is_gt(),
        NotGt => !a.cmp_num(b)?.is_gt(),
        Contains => contains(&text(a), &text(b)),
        NotContains => !contains(&text(a), &text(b)),
        Follows => *text(a) > *text(b),
        NotFollows => *text(a) <= *text(b),
        SortsAfter => subs::sorts_after(a, b),
        NotSortsAfter => !subs::sorts_after(a, b),
        _ => unreachable!("not a relation"),
    })
}

/// An operand whose value is read when the operation runs, after all operands have been evaluated: YottaDB hands local
/// variables over by reference, so `A+$$F` sees what F did to A.
pub enum Held { Val(Val), Local(Sym, Vec<Val>) }

/// Is the variable `name` compared, matched or used as a condition in `e`, as it is?
fn compares(e: &Ex, name: &[u8]) -> bool {
    let plain = |e: &Ex| matches!(e, Ex::L(s) if m_parse::sym_bytes(*s) == name);
    match e {
        Ex::L(_) => plain(e),
        Ex::Not(e) => compares(e, name),
        Ex::Logic { ab, .. } => compares(&ab.0, name) || compares(&ab.1, name),
        Ex::Match(p, _) => plain(&p.0),
        Ex::Bin(op, p) | Ex::BinLate(op, p) if is_relation(*op) => plain(&p.0) || plain(&p.1),
        _ => false,
    }
}

pub fn is_relation(op: BinOp) -> bool {
    !matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::IntDiv | BinOp::Mod | BinOp::Pow | BinOp::Cat)
}

impl Job {
    #[cold]
    pub fn undef_local(&self, s: Sym, subs: &[Val]) -> Box<Stop> {
        Fault::with(codes::LVUNDEF, subs::format_name(m_parse::sym_bytes(s), subs))
    }
    #[cold]
    pub fn undef_global(&self) -> Box<Stop> { Fault::with(codes::GVUNDEF, self.reference()) }
    /// $REFERENCE
    pub fn reference(&self) -> Vec<u8> {
        let Some(n) = &self.naked else { return vec![] };
        crate::refs::global_name(&n.name, &n.key)
    }

    pub fn truth(&mut self, e: &Ex) -> R<bool> {
        match e {
            Ex::Bin(op, ab) if is_relation(*op) => {
                let a = match self.ex(&ab.0) { Ok(a) => a, Err(e) => return self.unset(&ab.0, std::slice::from_ref(&ab.1), e) };
                let b = self.ex(&ab.1)?;
                relation(*op, &a, &b)
            }
            Ex::Not(e) => Ok(!self.truth(e)?),
            Ex::Logic { and, not, touch, early, ab } => Ok(self.logic(*and, *touch, early, ab)? != *not),
            e => Ok(self.ex(e)?.truth()?),
        }
    }
    fn logic(&mut self, and: bool, touch: bool, early: &[Early], ab: &(Ex, Ex)) -> R<bool> {
        let a = match self.truth(&ab.0) {
            Err(e) if self.found_late(&ab.0, &e) => { self.run_early(early)?; if touch { self.touch(&ab.1)? } return Err(e) }
            a => a?,
        };
        if !early.is_empty() { self.run_early(early)? }
        if a != and {
            if touch { self.touch(&ab.1)? }
            return Ok(a);
        }
        self.truth(&ab.1)
    }

    /// Did the condition fail for a variable without a value that is compared, matched or used as it is? That shows only
    /// when the comparison runs, which is after the global references around it have been made.
    #[cold]
    fn found_late(&self, e: &Ex, why: &Stop) -> bool {
        let Stop::Err(f) = why else { return false };
        f.e.code.num == codes::LVUNDEF.num && f.e.args.first().is_some_and(|name| compares(e, name))
    }

    /// Runs an expression with slots of its own; function calls in it may use others meanwhile.
    pub fn scope<T>(&mut self, n: usize, run: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let (base, len) = (self.sv.slot_base, self.sv.slots.len());
        self.sv.slot_base = len;
        self.sv.slots.resize(len + n, Slot::Empty);
        let r = run(self);
        if r.is_ok() { self.back_to(n - 1) }
        self.sv.slots.truncate(len);
        self.sv.slot_base = base;
        r
    }
    #[cold]
    fn retry(&mut self, e: &Ex, was: Box<Stop>) -> R<Val> { self.ex(e).and(Err(was)) }
    fn run_early(&mut self, early: &[Early]) -> R<()> {
        for (i, x) in early.iter().enumerate() {
            let done = match x {
                Early::Val(e) => { let v = self.ex(e)?; Slot::Val(v, self.naked.clone(), !matches!(e, Ex::Select(_))) }
                Early::Ref(v) => Slot::Ref(self.locate(v)?),
            };
            let at = self.sv.slot_base + i;
            self.sv.slots[at] = done;
        }
        Ok(())
    }
    /// Puts the last reference back to what it was behind an early part. Not if there are only $SELECTs up to there.
    fn back_to(&mut self, i: usize) {
        let mine = &self.sv.slots[self.sv.slot_base..];
        if !mine[..=i].iter().any(|s| matches!(s, Slot::Ref(_) | Slot::Val(_, _, true))) { return }
        match &mine[i] {
            Slot::Ref(Loc::G(g)) => self.naked = Some(g.clone()),
            Slot::Val(_, last, _) => self.naked = last.clone(),
            _ => {}
        }
    }
    pub fn early_ref(&self, i: usize) -> R<Loc> {
        match &self.sv.slots[self.sv.slot_base + i] { Slot::Ref(l) => Ok(l.clone()), _ => err(codes::VAREXPECTED) }
    }

    /// The part of an AND or OR that is not needed. YottaDB still runs some of it: every $SELECT and every indirection
    /// completely, and of the global references the subscripts and the naked indicator, without reading the nodes.
    fn touch(&mut self, e: &Ex) -> R<()> {
        match e {
            Ex::G(g) => self.make_ref(g),
            Ex::Ind(_) | Ex::Select(_) => self.ex(e).map(|_| ()),
            Ex::Extrinsic(c) => c.args.iter().flatten().try_for_each(|a| match a { Act::Val(e) | Act::RefInd(e) => self.touch(e), _ => Ok(()) }),
            Ex::L1(_, e) | Ex::Plus(e) | Ex::Minus(e) | Ex::Not(e) | Ex::Late(e) | Ex::Scope(_, e) => self.touch(e),
            Ex::Retry(p) => self.touch(&p.0),
            Ex::LN(_, v) | Ex::Cat(v) | Ex::CatLate(v) | Ex::Ss(_, v) => v.iter().try_for_each(|e| self.touch(e)),
            Ex::Bin(_, p) | Ex::BinLate(_, p) | Ex::Logic { ab: p, .. } => { self.touch(&p.0)?; self.touch(&p.1) }
            Ex::Match(p, _) => { self.touch(&p.0)?; if let PatIr::Ind(e) = &p.1 { self.touch(e)? } Ok(()) }
            // $NAME does not refer to the global; only its subscripts can.
            Ex::Fn(F::Name, a) | Ex::FnLate(F::Name, a) => a.iter().try_for_each(|a| match a {
                Fa::V(VRef::G(GRef::Naked(s) | GRef::Full { subs: s, .. }) | VRef::L(_, s)) => s.iter().try_for_each(|e| self.touch(e)),
                Fa::E(e) => self.touch(e),
                _ => Ok(()),
            }),
            Ex::Fn(_, a) | Ex::FnLate(_, a) => a.iter().try_for_each(|a| match a {
                Fa::Omit => Ok(()),
                Fa::E(e) => self.touch(e),
                Fa::V(v) => self.touch_ref(v),
            }),
            _ => Ok(()),
        }
    }
    fn touch_ref(&mut self, v: &VRef) -> R<()> {
        match v {
            VRef::G(g) => self.make_ref(g),
            VRef::Ind(_) => self.locate(v).map(|_| ()),
            VRef::L(_, s) => s.iter().try_for_each(|e| self.touch(e)),
            _ => Ok(()),
        }
    }

    pub fn ex(&mut self, e: &Ex) -> R<Val> {
        match e {
            Ex::Lit(v) => Ok(v.clone()),
            Ex::L(s) => {
                if let Some(c) = self.vars.get(*s) {
                    if let Some(v) = &c.borrow().val { return Ok(v.clone()) }
                }
                self.missing(*s, &[])
            }
            Ex::L1(s, e) => {
                let k = [self.ex(e)?];
                self.local(*s, &k)
            }
            Ex::LN(s, e) => {
                let k = self.subs(e)?;
                self.local(*s, &k)
            }
            Ex::G(g) => {
                self.make_ref(g)?;
                self.fetch()
            }
            Ex::Bin(op, ab) => {
                let a = match self.ex(&ab.0) { Ok(a) => a, Err(e) => return self.unset(&ab.0, std::slice::from_ref(&ab.1), e) };
                let b = self.ex(&ab.1)?;
                binary(*op, &a, &b)
            }
            Ex::BinLate(op, ab) => {
                let a = self.hold(&ab.0)?;
                let b = self.ex(&ab.1)?;
                let a = self.held(a)?;
                binary(*op, &a, &b)
            }
            Ex::Logic { and, not, touch, early, ab } => Ok(Val::bool(self.logic(*and, *touch, early, ab)? != *not)),
            Ex::Scope(n, e) => self.scope(*n, |j| j.ex(e)),
            Ex::Retry(p) => match self.ex(&p.0) { Err(e) if matches!(*e, Stop::Err(_)) => self.retry(&p.1, e), r => r },
            Ex::Slot(i) => Ok(match &self.sv.slots[self.sv.slot_base + i] {
                Slot::Val(v, ..) => { let v = v.clone(); self.back_to(*i); v }
                _ => Val::empty(),
            }),
            Ex::Back(i, e) => { let v = self.ex(e)?; self.back_to(*i); Ok(v) }
            Ex::GSlot(i) => { let l = self.early_ref(*i)?; self.settle(l)?; self.fetch() }
            Ex::Not(e) => Ok(Val::bool(!self.truth(e)?)),
            Ex::Plus(e) => { let v = self.ex(e)?; plus(&v) }
            Ex::Minus(e) => Ok(self.ex(e)?.minus()?),
            Ex::Cat(p) => self.concat(p),
            Ex::CatLate(p) => self.concat_late(p),
            Ex::Fn(f, a) => self.func(*f, a),
            Ex::FnLate(f, a) => {
                let mut v = Vec::with_capacity(a.len());
                for (i, x) in a.iter().enumerate() {
                    v.push(match x {
                        Fa::E(e) if crate::lower::by_reference(*f, i) => Some(self.hold(e)?),
                        Fa::E(e) => Some(Held::Val(self.ex(e)?)),
                        _ => None,
                    });
                }
                let mut now = Vec::with_capacity(v.len());
                for h in v { now.push(match h { Some(h) => Fa::E(Ex::Lit(self.held(h)?)), None => Fa::Omit }) }
                self.func(*f, &now)
            }
            Ex::Late(e) => self.ex(e),
            Ex::Select(v) => {
                for (c, e) in v { if self.truth(c)? { return self.ex(e) } }
                err(codes::SELECTFALSE)
            }
            Ex::Match(p, not) => {
                let v = match self.ex(&p.0) {
                    Ok(v) => v,
                    Err(e) => return match &p.1 { PatIr::Ind(x) if matches!(p.0, Ex::L(_)) => { self.ex(x)?; Err(e) } _ => Err(e) },
                };
                let hit = match &p.1 {
                    PatIr::Fixed(p) => m_value::pattern::matches(p, &text(&v)),
                    PatIr::Odd(p) => m_value::pattern::try_matches(p, &text(&v))?,
                    PatIr::Ind(e) => {
                        let p = self.ex(e)?;
                        let p = m_parse::parse_pattern_text(&text(&p))?;
                        m_value::pattern::try_matches(&p, &text(&v))?
                    }
                };
                Ok(Val::bool(hit != *not))
            }
            Ex::Sv(s) => self.special(*s),
            Ex::Called(p) => {
                let to = self.ex(&p.0)?;
                let v = p.1.iter().map(|e| self.ex(e)).collect::<R<Vec<_>>>()?;
                string(subs::format_name(&text(&to), &v))
            }
            Ex::Extrinsic(c) => self.extrinsic(c),
            Ex::Ind(i) => {
                let l = self.ind_loc(i)?;
                let l = self.settle(l)?;
                self.value(&l)
            }
            Ex::Text(e) => self.text_fn(e),
            Ex::Ss(n, a) => { let k = self.subs(a)?; self.ssvn_get(n, &k) }
            Ex::Raise(c) => err(*c),
            Ex::External(name) => Err(Fault::with(crate::codes::FNOTONSYS, name.clone())),
        }
    }
    /// First half of a late read: subscripts now, the value when `held` is called.
    pub fn hold(&mut self, e: &Ex) -> R<Held> {
        let (s, k) = match e {
            Ex::L(s) => return Ok(Held::Local(*s, vec![])),
            Ex::L1(s, e) => (*s, vec![self.ex(e)?]),
            Ex::LN(s, e) => (*s, self.subs(e)?),
            e => return Ok(Held::Val(self.ex(e)?)),
        };
        // A node must be there right away; a variable without subscripts may still come.
        self.local(s, &k)?;
        Ok(Held::Local(s, k))
    }
    pub fn held(&mut self, h: Held) -> R<Val> { match h { Held::Val(v) => Ok(v), Held::Local(s, k) => self.local(s, &k) } }

    /// `first` failed. If it is a variable without a value, that shows only when the operation runs: an error in the other
    /// operands comes before it.
    #[cold]
    pub fn unset<T>(&mut self, first: &Ex, rest: &[Ex], e: Box<Stop>) -> R<T> {
        if matches!(first, Ex::L(_)) { for x in rest { if !matches!(x, Ex::L(_)) { self.ex(x)?; } } }
        Err(e)
    }

    pub fn concat_late(&mut self, p: &[Ex]) -> R<Val> {
        let mut v = Vec::with_capacity(p.len());
        for e in p { v.push(self.hold(e)?) }
        let mut out = vec![];
        for h in v { out.extend_from_slice(&text(&self.held(h)?)) }
        string(out)
    }
    pub fn concat(&mut self, p: &[Ex]) -> R<Val> {
        if let [a, b] = p {
            let a = match self.ex(a) { Ok(v) => v, Err(e) => return self.unset(a, std::slice::from_ref(b), e) };
            let b = self.ex(b)?;
            let (a, b) = (text(&a), text(&b));
            let n = a.len() + b.len();
            if n <= 64 {
                let mut buf = [0u8; 64];
                buf[..a.len()].copy_from_slice(&a);
                buf[a.len()..n].copy_from_slice(&b);
                return Ok(Val::str(&buf[..n]));
            }
            if n > MAX_STRING { return err(codes::MAXSTRLEN) }
            let mut out = Vec::with_capacity(n);
            out.extend_from_slice(&a);
            out.extend_from_slice(&b);
            return Ok(Val::Str(Rc::from(out)));
        }
        let mut out = Vec::with_capacity(64);
        for (i, e) in p.iter().enumerate() {
            let v = match self.ex(e) { Ok(v) => v, Err(x) => return self.unset(e, &p[i + 1..], x) };
            out.extend_from_slice(&text(&v));
        }
        string(out)
    }

    pub fn subs(&mut self, s: &[Ex]) -> R<Vec<Val>> {
        if s.len() > 31 { return err(codes::MAXNRSUBSCRIPTS) }
        let mut v = Vec::with_capacity(s.len());
        for (i, e) in s.iter().enumerate() {
            v.push(match e {
                Ex::Late(_) => return self.subs_late(s),
                e => match self.ex(e) { Ok(v) => v, Err(x) => return self.unset(e, &s[i + 1..], x) },
            });
        }
        Ok(v)
    }
    /// Nothing before the first `Late` has a side effect that matters, so starting again is fine.
    fn subs_late(&mut self, s: &[Ex]) -> R<Vec<Val>> {
        let mut held = Vec::with_capacity(s.len());
        for e in s { held.push(match e { Ex::Late(e) => self.hold(e)?, e => Held::Val(self.ex(e)?) }) }
        held.into_iter().map(|h| self.held(h)).collect()
    }
    #[inline]
    fn local(&mut self, s: Sym, k: &[Val]) -> R<Val> {
        if let Some(c) = self.vars.get(s) {
            if let Some(v) = c.borrow().at(k).and_then(|n| n.val.as_ref()) { return Ok(v.clone()) }
        }
        self.missing(s, k)
    }
    #[cold]
    pub fn missing(&mut self, s: Sym, k: &[Val]) -> R<Val> {
        if self.sv.noundef { return Ok(Val::empty()) }
        Err(self.undef_local(s, k))
    }
}

/// A string result, if it is not too long.
pub fn string(v: Vec<u8>) -> R<Val> {
    if v.len() > MAX_STRING { return err(codes::MAXSTRLEN) }
    Ok(Val::Str(Rc::from(v)))
}
