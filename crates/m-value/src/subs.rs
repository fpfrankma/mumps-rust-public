//! Subscripts and their order: the empty string, then canonical numbers by value, then other strings by byte.
//!
//! Key of one subscript (no encoded subscript is a prefix of another, and none starts with 0x00 or 0xFF):
//!
//! | Value | Bytes |
//! |---|---|
//! | "" | `01` |
//! | negative number | `7F - (n + 42)`, then `FF - (pair + 1)` for each two digits, then `FF` |
//! | 0 | `80` |
//! | positive number | `81 + (n + 42)`, then `pair + 1` for each two digits, then `00` |
//! | other string | `F0`, the bytes, then `00`; inside, 0 is written `01 01` and 1 is written `01 02` |
//!
//! `n` is the number's magnitude: the value is 0.dddd * 10^n with a nonzero first digit, -42 <= n <= 47.
use crate::{Num, Val};
use std::cmp::Ordering;

const EMPTY: u8 = 0x01;
const ZERO: u8 = 0x80;
const STRING: u8 = 0xF0;
const LOW: i32 = 42;

/// One subscript in a form whose byte order is M's order. Lists of subscripts are joined, each one ended so that a node
/// sorts before its children and a parent's key is a prefix of its children's keys. The same bytes are the storage key.
pub fn encode_one(v: &Val, out: &mut Vec<u8>) {
    match class(v) {
        Class::Empty => out.push(EMPTY),
        Class::Num(n) => encode_num(n, out),
        Class::Str(s) => encode_str(s, out),
    }
}
pub fn encode(v: &[Val]) -> Vec<u8> {
    let mut o = Vec::with_capacity(v.len() * 8);
    for x in v {
        encode_one(x, &mut o)
    }
    o
}

enum Class<'a> {
    Empty,
    Num(Num),
    Str(&'a [u8]),
}
fn class(v: &Val) -> Class<'_> {
    match v {
        Val::Int(i) => Class::Num(Num::from_i64(*i)),
        Val::Num(n) => Class::Num(*n),
        Val::Str(s) => class_str(s),
        Val::Buf(s) => class_str(s),
    }
}

fn class_str(s: &[u8]) -> Class<'_> {
    if s.is_empty() { return Class::Empty }
    match Num::parse_canonical(s) {
        Some(n) => Class::Num(n),
        None => Class::Str(s),
    }
}

fn encode_num(n: Num, out: &mut Vec<u8>) {
    let (mut m, e) = n.parts();
    if m == 0 {
        return out.push(ZERO);
    }
    let digits = m.ilog10() as i32 + 1;
    let mag = (digits + e + LOW) as u8;
    // two digits per byte from the front; an odd count gets a zero at the end
    if digits % 2 == 1 {
        m *= 10;
    }
    let mut buf = [0u8; 9];
    let mut i = 9;
    while m > 0 {
        let pair = (m % 100) as u8;
        m /= 100;
        // integers may have trailing zeros, which the exponent already tells
        if pair != 0 || i < 9 {
            i -= 1;
            buf[i] = pair + 1;
        }
    }
    if n.is_neg() {
        out.push(ZERO - 1 - mag);
        out.extend(buf[i..].iter().map(|b| 0xFF - b));
        out.push(0xFF);
    } else {
        out.push(ZERO + 1 + mag);
        out.extend_from_slice(&buf[i..]);
        out.push(0);
    }
}

fn encode_str(s: &[u8], out: &mut Vec<u8>) {
    out.reserve(s.len() + 2);
    out.push(STRING);
    let mut rest = s;
    while let Some(i) = rest.iter().position(|b| *b <= 1) {
        out.extend_from_slice(&rest[..i]);
        out.extend_from_slice(&[1, rest[i] + 1]);
        rest = &rest[i + 1..];
    }
    out.extend_from_slice(rest);
    out.push(0);
}

/// Reads one subscript from the front of `key` and returns it with its encoded length. Bytes that no `encode_one` wrote
/// give the empty string and at most the whole length.
pub fn decode_one(key: &[u8]) -> (Val, usize) {
    match key.first() {
        Some(&ZERO) => (Val::Int(0), 1),
        Some(&STRING) => {
            let end = key.iter().position(|b| *b == 0).unwrap_or(key.len());
            let s = &key[1..end];
            let v = if s.contains(&1) { Val::str(&unescape(s)) } else { Val::str(s) };
            (v, (end + 1).min(key.len()))
        }
        Some(&b) if b > EMPTY && b < STRING => decode_num(key),
        _ => (Val::empty(), key.len().min(1)),
    }
}

/// The encoded length of the first subscript, without building it.
pub fn len_one(key: &[u8]) -> usize {
    let end = match key.first() {
        Some(&b) if b > EMPTY && b < ZERO => 0xFF,
        Some(&b) if b > ZERO => 0,
        _ => return key.len().min(1),
    };
    key.iter().skip(1).position(|b| *b == end).map_or(key.len(), |i| i + 2)
}

fn unescape(s: &[u8]) -> Vec<u8> {
    let mut o = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i] == 1 && i + 1 < s.len() {
            i += 1;
            o.push(s[i].wrapping_sub(1));
        } else {
            o.push(s[i]);
        }
        i += 1;
    }
    o
}

fn decode_num(key: &[u8]) -> (Val, usize) {
    let neg = key[0] < ZERO;
    let mag = if neg { ZERO - 1 - key[0] } else { key[0] - ZERO - 1 } as i32 - LOW;
    let flip = if neg { 0xFF } else { 0 };
    let len = len_one(key);
    let (mut m, mut n) = (0u64, 0);
    for b in key[1..].iter().map(|b| b ^ flip).take_while(|b| *b != 0).take(9) {
        m = m * 100 + (b - 1).min(99) as u64;
        n += 2;
    }
    (Num::from_parts(neg, m, mag - n).map_or_else(|_| Val::empty(), Val::from), len)
}

/// M's order of two subscripts.
pub fn collate(a: &Val, b: &Val) -> Ordering {
    match (class(a), class(b)) {
        (Class::Num(x), Class::Num(y)) => x.cmp(y),
        (Class::Str(x), Class::Str(y)) => x.cmp(y),
        (Class::Empty, Class::Empty) => Ordering::Equal,
        (Class::Empty, _) | (Class::Num(_), Class::Str(_)) => Ordering::Less,
        _ => Ordering::Greater,
    }
}

/// The `]]` operator: does `a` sort after `b`?
pub fn sorts_after(a: &Val, b: &Val) -> bool { collate(a, b) == Ordering::Greater }

/// `^X(1,"a")` text as $NAME and $QUERY give it.
pub fn format_name(name: &[u8], subs: &[Val]) -> Vec<u8> {
    let mut o = Vec::with_capacity(name.len() + subs.len() * 8 + 2);
    o.extend_from_slice(name);
    for (i, s) in subs.iter().enumerate() {
        o.push(if i == 0 { b'(' } else { b',' });
        push_literal(s, &mut o);
    }
    if !subs.is_empty() {
        o.push(b')');
    }
    o
}

/// The value as ZWRITE writes it: canonical numbers bare, strings in quotes, control bytes as $C().
pub fn push_literal(v: &Val, out: &mut Vec<u8>) {
    match class(v) {
        Class::Num(n) => n.push_to(out),
        Class::Empty => out.extend_from_slice(b"\"\""),
        Class::Str(s) => push_quoted(s, out),
    }
}

/// The bytes that YottaDB writes as they are; the others are exactly those of pattern code C.
fn graphic(b: u8) -> bool { matches!(b, 0x20..=0x7E | 0xA0..=0xFE) }

/// `"a"_$C(10,13)_"b"`: a string expression for `s`, also when it looks like a number.
pub fn push_quoted(s: &[u8], out: &mut Vec<u8>) {
    if s.is_empty() {
        return out.extend_from_slice(b"\"\"");
    }
    let mut i = 0;
    while i < s.len() {
        if i > 0 {
            out.push(b'_');
        }
        let shown = graphic(s[i]);
        let end = s[i..].iter().position(|b| graphic(*b) != shown).map_or(s.len(), |n| i + n);
        if shown {
            out.push(b'"');
            for &b in &s[i..end] {
                if b == b'"' {
                    out.push(b'"');
                }
                out.push(b);
            }
            out.push(b'"');
        } else {
            out.extend_from_slice(b"$C(");
            for (k, &b) in s[i..end].iter().enumerate() {
                if k > 0 {
                    out.push(b',');
                }
                crate::num::push_int(b as i64, out);
            }
            out.push(b')');
        }
        i = end;
    }
}
