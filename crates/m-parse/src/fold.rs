//! Expressions made only of literals. YottaDB works these out while it compiles, and that shows in one place: a constant
//! false IF drops the rest of the line, so a syntax error behind it comes at once. See `line.rs`. A GOTO that always jumps
//! drops it too.

use crate::ast::*;
use m_value::{err::codes::NUMOFLOW, pattern, Val};
use std::cmp::Ordering::{Greater, Less};

/// The value, or `None` if something in it is no literal or it has no value. The functions `$CHAR`, `$EXTRACT`, `$ASCII`
/// and `$PIECE`, which YottaDB works out too, are left alone: nobody writes IF with a constant one.
pub(crate) fn constant(e: &Expr) -> Option<Val> {
    match e {
        Expr::Lit(v) => Some(v.clone()),
        Expr::Un(op, e) => {
            let v = constant(e)?;
            match op {
                UnOp::Plus => v.plus().ok(),
                UnOp::Minus => v.minus().ok(),
                UnOp::Not => Some(Val::bool(!v.truth().ok()?)),
            }
        }
        Expr::Bin(op, a, b) => two(*op, constant(a)?, constant(b)?),
        Expr::Select(v) => {
            for (when, value) in v { if constant(when)?.truth().ok()? { return constant(value) } }
            None
        }
        Expr::Match { v, pat: PatRef::Fixed(p), not } => Some(Val::bool(pattern::matches(p, &constant(v)?.bytes()) != *not)),
        // What takes the place of an unknown function is empty, and of a number that is too large, large
        e => Some(if e.raises()? == NUMOFLOW { Val::str(b"1E46") } else { Val::str(b"") }),
    }
}

fn two(op: BinOp, a: Val, b: Val) -> Option<Val> {
    use BinOp::*;
    let is = |yes: bool| Some(Val::bool(yes));
    let order = || a.cmp_num(&b).ok();
    let truths = || Some((a.truth().ok()?, b.truth().ok()?));
    let contains = || { let (a, b) = (a.bytes(), b.bytes()); b.is_empty() || a.windows(b.len()).any(|w| w == &*b) };
    match op {
        Add => a.add(&b).ok(),
        Sub => a.sub(&b).ok(),
        Mul => a.mul(&b).ok(),
        Div => a.div(&b).ok(),
        IntDiv => a.int_div(&b).ok(),
        Mod => a.modulo(&b).ok(),
        Pow => a.pow(&b).ok(),
        Cat => Some(Val::str(&[a.bytes(), b.bytes()].concat())),
        Eq => is(a == b),
        NotEq => is(a != b),
        Lt => is(order()? == Less),
        NotLt => is(order()? != Less),
        Gt => is(order()? == Greater),
        NotGt => is(order()? != Greater),
        Follows => is(a.bytes() > b.bytes()),
        NotFollows => is(a.bytes() <= b.bytes()),
        Contains => is(contains()),
        NotContains => is(!contains()),
        And | AndIf => truths().and_then(|(a, b)| is(a && b)),
        NotAnd => truths().and_then(|(a, b)| is(!(a && b))),
        Or | OrIf => truths().and_then(|(a, b)| is(a || b)),
        NotOr => truths().and_then(|(a, b)| is(!(a || b))),
        SortsAfter | NotSortsAfter => None,
    }
}
