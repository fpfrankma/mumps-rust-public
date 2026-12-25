//! Values, numbers, collation, patterns and the functions that need nothing but their arguments.
//!
//! A value is a byte string. `Val` also has numeric forms so that arithmetic does not go through text each time; a
//! numeric form always stands for its canonical text, so `Val::Int(5)` and the string "5" cannot be told apart by M code.
//! Values stay inside one job (thread). Anything shared between jobs is plain bytes.
//!
//! # `Val::Int` holds at most 18 digits
//!
//! An i64 can hold 19 digits, but no YottaDB number can: `W 1234567890123456789` writes 1234567890123456780, `W 2**62`
//! writes 4611686018427387900, and as a subscript the string "1234567890123456789" collates as a string while
//! "1234567890123456780" is a number. So an `Int` outside ±(10^18 - 1) could stand for text that no number has. The rule:
//!
//! - Make an `Int` from a count or an i64 of unknown size with `Val::from(i64)`; it cuts to 18 digits when it must.
//! - Every operation here keeps the rule, and `Num::as_i64` answers `None` for 10^18 and above even though some of those
//!   fit an i64 (they become `Val::Num`).
//! - `Val::Int(x)` written directly is fine for small numbers. If a too large one is made by mistake, `bytes`, `num` and
//!   the arithmetic treat it as the cut number, so text and value still agree.

pub mod err;
pub mod func;
pub mod num;
pub mod pattern;
pub mod subs;

pub use err::{Code, MErr, Res};
pub use num::Num;
use num::LIMIT;
use std::borrow::Cow;
use std::cmp::Ordering;
use std::rc::Rc;

/// The longest string YottaDB makes; more is MAXSTRLEN.
pub const MAX_STRING: usize = 1_048_576;

#[derive(Clone, Debug)]
pub enum Val {
    /// At most 18 digits, see the crate's notes.
    Int(i64),
    /// Canonical, and not an integer that fits `Int`.
    Num(Num),
    Str(Rc<[u8]>),
    /// A string that something was appended to. It has room behind it, so the next time nothing has to be copied, if nobody
    /// else holds it. Only [`Val::append`] and [`Val::set_extract`] make these.
    Buf(Rc<Vec<u8>>),
}
/// From this length on strings that change get room to grow.
const LONG: usize = 256;

fn small(i: i64) -> bool { -LIMIT < i && i < LIMIT }

impl Val {
    pub fn empty() -> Val { Val::Str(Rc::from(&b""[..])) }
    pub fn str(b: &[u8]) -> Val { Val::Str(Rc::from(b)) }
    pub fn bool(b: bool) -> Val { Val::Int(b as i64) }
    /// The bytes of a string. None for a number.
    pub fn as_str(&self) -> Option<&[u8]> {
        match self {
            Val::Str(s) => Some(s),
            Val::Buf(s) => Some(s),
            Val::Int(_) | Val::Num(_) => None,
        }
    }
    /// The text. Numbers give their canonical text.
    pub fn bytes(&self) -> Cow<'_, [u8]> {
        self.as_str().map_or_else(|| {
            let mut o = Vec::with_capacity(20);
            self.push_to(&mut o);
            Cow::Owned(o)
        }, Cow::Borrowed)
    }
    /// The string as a buffer to change in place. It is copied if somebody else holds it too, or if it had no room yet.
    fn buffer(&mut self, more: usize) -> &mut Vec<u8> {
        if !matches!(self, Val::Buf(b) if Rc::strong_count(b) == 1) {
            let s = self.bytes();
            let len = s.len() + more;
            let mut v = Vec::with_capacity(len.max(MAX_STRING.min(len * 2)));
            v.extend_from_slice(&s);
            *self = Val::Buf(Rc::new(v));
        }
        let Val::Buf(b) = self else { unreachable!("made above") };
        Rc::make_mut(b)
    }
    /// `X=X_Y`
    pub fn append(&mut self, more: &[u8]) -> Res<()> {
        let old = self.bytes();
        let (a, n) = (old.len(), old.len() + more.len());
        if n > MAX_STRING { return Err(MErr::new(err::codes::MAXSTRLEN)) }
        if n < LONG {
            let mut s = [0; LONG];
            s[..a].copy_from_slice(&old);
            s[a..n].copy_from_slice(more);
            *self = Val::str(&s[..n]);
        } else {
            drop(old);
            self.buffer(more.len()).extend_from_slice(more);
        }
        Ok(())
    }
    /// `SET $EXTRACT(X,from,to)=v` for a longer string, where it is. False if that is not worth it or not possible: then nothing
    /// has happened, and [`func::set_extract`] is to do it.
    pub fn set_extract(&mut self, from: i64, to: i64, v: &[u8]) -> bool {
        let Some(n) = self.as_str().map(<[u8]>::len).filter(|n| *n >= LONG) else { return false };
        match func::extract_size(n, from, to, v.len()) {
            Some(size) if size <= MAX_STRING => {
                func::set_extract_in(self.buffer(size.saturating_sub(n)), from, to, v);
                true
            }
            _ => false,
        }
    }
    /// Appends the text, for concatenation and output without a buffer in between.
    pub fn push_to(&self, out: &mut Vec<u8>) {
        match self {
            Val::Str(s) => out.extend_from_slice(s),
            Val::Buf(s) => out.extend_from_slice(s),
            Val::Int(i) if small(*i) => num::push_int(*i, out),
            Val::Int(i) => Num::from_i64(*i).push_to(out),
            Val::Num(n) => n.push_to(out),
        }
    }
    /// Numeric interpretation: the longest numeric prefix, else 0. Overflow is NUMOFLOW.
    pub fn num(&self) -> Res<Num> {
        match self {
            Val::Int(i) => Ok(Num::from_i64(*i)),
            Val::Num(n) => Ok(*n),
            Val::Str(s) => Num::parse_prefix(s),
            Val::Buf(s) => Num::parse_prefix(s),
        }
    }
    pub fn truth(&self) -> Res<bool> {
        match self {
            Val::Int(i) => Ok(*i != 0),
            v => Ok(!v.num()?.is_zero()),
        }
    }
    /// Integer interpretation, truncated toward zero, clamped to i64.
    pub fn int(&self) -> Res<i64> {
        match self {
            Val::Int(i) => Ok(*i),
            v => Ok(v.num()?.trunc_i64()),
        }
    }
    pub fn is_empty(&self) -> bool { self.as_str().is_some_and(<[u8]>::is_empty) }

    /// Unary plus.
    pub fn plus(&self) -> Res<Val> {
        match self {
            Val::Int(i) if small(*i) => Ok(Val::Int(*i)),
            v => v.num().map(Val::from),
        }
    }
    /// Unary minus.
    pub fn minus(&self) -> Res<Val> {
        match self {
            Val::Int(i) if small(*i) => Ok(Val::Int(-*i)),
            v => Ok(v.num()?.neg().into()),
        }
    }
    pub fn add(&self, o: &Val) -> Res<Val> {
        if let (Val::Int(a), Val::Int(b)) = (self, o) {
            if let Some(s) = a.checked_add(*b).filter(|s| small(*s) && small(*a) && small(*b)) {
                return Ok(Val::Int(s));
            }
        }
        Ok(self.num()?.add(o.num()?)?.into())
    }
    pub fn sub(&self, o: &Val) -> Res<Val> {
        if let (Val::Int(a), Val::Int(b)) = (self, o) {
            if let Some(s) = a.checked_sub(*b).filter(|s| small(*s) && small(*a) && small(*b)) {
                return Ok(Val::Int(s));
            }
        }
        Ok(self.num()?.sub(o.num()?)?.into())
    }
    pub fn mul(&self, o: &Val) -> Res<Val> {
        if let (Val::Int(a), Val::Int(b)) = (self, o) {
            if let Some(p) = a.checked_mul(*b).filter(|p| small(*p) && small(*a) && small(*b)) {
                return Ok(Val::Int(p));
            }
        }
        Ok(self.num()?.mul(o.num()?)?.into())
    }
    pub fn div(&self, o: &Val) -> Res<Val> { Ok(self.num()?.div(o.num()?)?.into()) }
    /// `\`
    pub fn int_div(&self, o: &Val) -> Res<Val> { Ok(self.num()?.int_div(o.num()?)?.into()) }
    /// `#`
    pub fn modulo(&self, o: &Val) -> Res<Val> { Ok(self.num()?.modulo(o.num()?)?.into()) }
    /// `**`
    pub fn pow(&self, o: &Val) -> Res<Val> { Ok(self.num()?.pow(o.num()?)?.into()) }
    /// Numeric comparison, for `<` and `>`.
    pub fn cmp_num(&self, o: &Val) -> Res<Ordering> {
        match (self, o) {
            (Val::Int(a), Val::Int(b)) if small(*a) && small(*b) => Ok(a.cmp(b)),
            _ => Ok(self.num()?.cmp(o.num()?)),
        }
    }
}

/// The `=` operator: the same text. No allocation.
impl PartialEq for Val {
    fn eq(&self, o: &Val) -> bool {
        // a number's text is canonical, so only canonical text can equal it
        let same = |s: &[u8], n: Num| Num::parse_canonical(s) == Some(n);
        match (self, o) {
            (Val::Int(a), Val::Int(b)) if small(*a) && small(*b) => a == b,
            (Val::Int(a), Val::Int(b)) => Num::from_i64(*a) == Num::from_i64(*b),
            (Val::Num(a), Val::Num(b)) => a == b,
            (Val::Num(n), Val::Int(i)) | (Val::Int(i), Val::Num(n)) => *n == Num::from_i64(*i),
            (s, Val::Int(i)) | (Val::Int(i), s) => s.as_str().is_some_and(|s| same(s, Num::from_i64(*i))),
            (s, Val::Num(n)) | (Val::Num(n), s) => s.as_str().is_some_and(|s| same(s, *n)),
            (a, b) => a.as_str() == b.as_str(),
        }
    }
}
impl Eq for Val {}

impl From<Num> for Val {
    fn from(n: Num) -> Val {
        match n.as_i64() {
            Some(i) => Val::Int(i),
            None => Val::Num(n),
        }
    }
}
/// Cuts to 18 digits, as the crate's notes explain.
impl From<i64> for Val {
    fn from(i: i64) -> Val {
        if small(i) { Val::Int(i) } else { Num::from_i64(i).into() }
    }
}
