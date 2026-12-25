//! Intrinsic functions that depend only on their arguments. Positions count from 1, as in M.
//!
//! `set_extract` and `set_piece` cannot fail, but M can ask them for a string of any length. A result longer than
//! `MAX_STRING` is cut soon after it, so the caller must check the length and raise MAXSTRLEN.
use crate::err::{codes, MErr};
use crate::num::{push_int, Num};
use crate::{Res, Val, MAX_STRING};

pub fn ascii(s: &[u8], pos: i64) -> i64 {
    usize::try_from(pos.wrapping_sub(1)).ok().and_then(|i| s.get(i)).map_or(-1, |b| *b as i64)
}

/// Codes outside 0-255 give nothing.
pub fn chars(codes: &[i64]) -> Vec<u8> { codes.iter().filter_map(|c| u8::try_from(*c).ok()).collect() }

/// YottaDB keeps positions in 32 bits: larger ones all become this one.
const FAR: i64 = i32::MAX as i64;

/// `from..to` as a range of indexes that may lie past the end, or None if it holds no position at all.
fn span(from: i64, to: i64) -> Option<(usize, usize)> {
    let (from, to) = (from.clamp(1, FAR), to.min(FAR));
    (to >= from).then_some((from as usize - 1, to as usize))
}

pub fn extract(s: &[u8], from: i64, to: i64) -> &[u8] {
    match span(from, to) {
        Some((a, b)) if a < s.len() => &s[a..b.min(s.len())],
        _ => b"",
    }
}

/// `SET $EXTRACT(s,from,to)=v`. Blanks fill a gap between the end of `s` and `from`.
pub fn set_extract(s: &[u8], from: i64, to: i64, v: &[u8]) -> Vec<u8> {
    let Some((a, b)) = span(from, to) else { return s.to_vec() };
    let a = a.min(MAX_STRING + 1);
    let mut o = Vec::with_capacity(a.max(s.len()) + v.len());
    o.extend_from_slice(&s[..a.min(s.len())]);
    o.resize(a, b' ');
    o.extend_from_slice(v);
    o.extend_from_slice(s.get(b..).unwrap_or(b""));
    o
}

/// How long the result of [`set_extract`] is, for a string of length `len`. None if nothing changes.
pub fn extract_size(len: usize, from: i64, to: i64, new: usize) -> Option<usize> {
    let (a, b) = span(from, to)?;
    Some(a.saturating_add(new).saturating_add(len.saturating_sub(b)))
}
/// [`set_extract`] in place. The caller has looked at the size.
pub fn set_extract_in(s: &mut Vec<u8>, from: i64, to: i64, v: &[u8]) {
    let Some((a, b)) = span(from, to) else { return };
    if s.len() < a { s.resize(a, b' ') }
    let b = b.clamp(a, s.len());
    if b - a == v.len() { s[a..b].copy_from_slice(v) } else { s.splice(a..b, v.iter().copied()); }
}

fn position(s: &[u8], what: &[u8]) -> Option<usize> {
    let (first, rest) = what.split_first()?;
    let mut at = 0;
    loop {
        at += s[at..].iter().position(|b| b == first)?;
        if s[at + 1..].starts_with(rest) {
            return Some(at);
        }
        at += 1;
    }
}

/// $FIND: the position after `what`, or 0.
pub fn find(s: &[u8], what: &[u8], start: i64) -> i64 {
    let start = start.clamp(1, FAR);
    if what.is_empty() {
        return start;
    }
    let from = start as usize - 1;
    match s.get(from..).and_then(|s| position(s, what)) {
        Some(i) => (from + i + what.len() + 1) as i64,
        None => 0,
    }
}

/// $LENGTH(s,delim): how many pieces.
pub fn pieces(s: &[u8], delim: &[u8]) -> i64 {
    match delim {
        [] => 0,
        [d] => s.iter().filter(|b| *b == d).count() as i64 + 1,
        _ => {
            let (mut n, mut rest) = (1, s);
            while let Some(i) = position(rest, delim) {
                n += 1;
                rest = &rest[i + delim.len()..];
            }
            n
        }
    }
}

/// Index after the `n`th delimiter from `at`, or how many there were if fewer.
fn skip(s: &[u8], delim: &[u8], mut at: usize, n: i64) -> Result<usize, i64> {
    for k in 0..n {
        match position(&s[at..], delim) {
            Some(i) => at += i + delim.len(),
            None => return Err(k),
        }
    }
    Ok(at)
}

/// Positions are 32-bit numbers in YottaDB and the count of pieces wraps around, which shows when `to` or `from` is
/// close to -2**31: `$P("a,b,c",",",2,-2147483648)` is "b,c".
pub fn piece<'a>(s: &'a [u8], delim: &[u8], from: i64, to: i64) -> &'a [u8] {
    let short = |n: i64| n.clamp(i32::MIN as i64, FAR) as i32;
    let before = short(from).wrapping_sub(1).max(0);
    let count = short(to).wrapping_sub(before);
    if count <= 0 || delim.is_empty() {
        return b"";
    }
    match skip(s, delim, 0, before as i64) {
        Ok(a) => &s[a..end_of(s, delim, a, count as i64 - 1)],
        Err(_) => b"",
    }
}

/// End of the piece that lies `n` pieces after the one starting at `a`.
fn end_of(s: &[u8], delim: &[u8], a: usize, n: i64) -> usize {
    skip(s, delim, a, n).ok().and_then(|b| Some(b + position(&s[b..], delim)?)).unwrap_or(s.len())
}

/// `SET $PIECE(s,delim,from,to)=v`. Delimiters are added until piece `from` exists.
pub fn set_piece(s: &[u8], delim: &[u8], from: i64, to: i64, v: &[u8]) -> Vec<u8> {
    let (from, to) = (from.clamp(1, FAR), to.min(FAR));
    if to < from {
        return s.to_vec();
    }
    let mut o = Vec::with_capacity(s.len() + v.len() + delim.len());
    match skip(s, delim, 0, from - 1) {
        Ok(a) => {
            o.extend_from_slice(&s[..a]);
            o.extend_from_slice(v);
            o.extend_from_slice(&s[end_of(s, delim, a, to - from)..]);
        }
        Err(have) => {
            o.extend_from_slice(s);
            if !delim.is_empty() {
                for _ in have..from - 1 {
                    if o.len() > MAX_STRING {
                        break;
                    }
                    o.extend_from_slice(delim);
                }
            }
            o.extend_from_slice(v);
        }
    }
    o
}

pub fn reverse(s: &[u8]) -> Vec<u8> { s.iter().rev().copied().collect() }

pub fn translate(s: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    const SAME: u16 = 256;
    const DROP: u16 = 257;
    let mut map = [SAME; 256];
    // backwards, so that the first mention of a character wins
    for (i, &b) in from.iter().enumerate().rev() {
        map[b as usize] = to.get(i).map_or(DROP, |t| *t as u16);
    }
    let mut o = Vec::with_capacity(s.len());
    for &b in s {
        match map[b as usize] {
            SAME => o.push(b),
            DROP => {}
            t => o.push(t as u8),
        }
    }
    o
}

/// A number with a fixed count of decimals, rounded half away from zero: its sign and its text without the sign.
/// Something that rounds to zero has no sign.
fn fixed(n: Num, decimals: usize) -> (bool, Vec<u8>) {
    let (mut m, mut e) = n.parts();
    let cut = -(e as i64) - decimals as i64;
    if cut > 18 {
        (m, e) = (0, 0);
    } else if cut > 0 {
        let p = 10u64.pow(cut as u32);
        m = m / p + (m % p >= p / 2) as u64;
        e += cut as i32;
    }
    let mut d = vec![];
    push_int(m as i64, &mut d);
    if m != 0 && e > 0 {
        d.resize(d.len() + e as usize, b'0');
    }
    let have = (-e).max(0) as usize; // decimals already in `d`
    let mut o = Vec::with_capacity(d.len() + decimals + 2);
    if d.len() > have {
        o.extend_from_slice(&d[..d.len() - have]);
    } else {
        o.push(b'0');
    }
    if decimals > 0 {
        o.push(b'.');
        let point = o.len();
        o.resize(point + have.saturating_sub(d.len()), b'0');
        o.extend_from_slice(&d[d.len().saturating_sub(have)..]);
        o.resize(point + decimals, b'0');
    }
    (n.is_neg() && m != 0, o)
}

/// Checks a width and a count of decimals. YottaDB keeps this much room for the number itself, needed or not.
fn decimals(width: i64, d: i64) -> Res<usize> {
    const ROOM: i64 = 66;
    if width.max(0).saturating_add(d) > MAX_STRING as i64 - ROOM {
        return Err(MErr::new(codes::MAXSTRLEN));
    }
    usize::try_from(d).map_err(|_| MErr::new(codes::JUSTFRACT))
}

pub fn fnumber(v: &Val, fmt: &[u8], dec: Option<i64>) -> Res<Vec<u8>> {
    let dec = dec.map(|d| decimals(0, d)).transpose()?;
    let n = v.num()?;
    let (mut plus, mut minus, mut trail, mut paren, mut comma, mut point) = (false, false, false, false, false, false);
    for c in fmt {
        match c {
            b'+' => plus = true,
            b'-' => minus = true,
            b'T' | b't' => trail = true,
            b'P' | b'p' => paren = true,
            b',' => comma = true,
            b'.' => point = true,
            c => return Err(MErr { code: codes::FNUMARG, args: vec![fmt.to_vec(), vec![*c]] }),
        }
    }
    if paren && (plus || minus || trail) || comma && point {
        return Err(MErr::with(codes::FNARGINC, fmt));
    }
    let (neg, text) = match dec {
        Some(d) => fixed(n, d),
        None => {
            let mut t = vec![];
            n.push_abs(&mut t);
            (n.is_neg(), t)
        }
    };
    let sign = match (neg, plus && !neg && text.iter().any(|b| (b'1'..=b'9').contains(b))) {
        (true, _) if !minus => Some(b'-'),
        (_, true) => Some(b'+'),
        _ => None,
    };
    let mut o = Vec::with_capacity(text.len() * 4 / 3 + 3);
    if paren {
        o.push(if neg { b'(' } else { b' ' });
    } else if !trail {
        o.extend(sign);
    }
    if comma || point {
        push_grouped(&text, point, &mut o);
    } else {
        o.extend_from_slice(&text);
    }
    if paren {
        o.push(if neg { b')' } else { b' ' });
    } else if trail {
        o.push(sign.unwrap_or(b' '));
    }
    Ok(o)
}

/// Thousands apart; `european` swaps point and comma.
fn push_grouped(text: &[u8], european: bool, out: &mut Vec<u8>) {
    let whole = text.iter().position(|b| *b == b'.').unwrap_or(text.len());
    let (sep, point) = if european { (b'.', b',') } else { (b',', b'.') };
    for (i, b) in text[..whole].iter().enumerate() {
        if i > 0 && (whole - i) % 3 == 0 {
            out.push(sep);
        }
        out.push(*b);
    }
    if whole < text.len() {
        out.push(point);
        out.extend_from_slice(&text[whole + 1..]);
    }
}

pub fn justify(v: &Val, width: i64, dec: Option<i64>) -> Res<Vec<u8>> {
    let text = match dec {
        None => v.bytes(),
        Some(d) => {
            let d = decimals(width, d)?;
            let (neg, mut t) = fixed(v.num()?, d);
            if neg {
                t.insert(0, b'-');
            }
            t.into()
        }
    };
    let width = usize::try_from(width).unwrap_or(0);
    if width > MAX_STRING {
        return Err(MErr::new(codes::MAXSTRLEN));
    }
    if width <= text.len() {
        return Ok(text.into_owned());
    }
    let mut o = Vec::with_capacity(width);
    o.resize(width - text.len(), b' ');
    o.extend_from_slice(&text);
    Ok(o)
}

/// A name with subscripts, taken apart.
struct Name<'a> {
    env: Option<Vec<u8>>,
    /// With the caret, without the environment.
    base: Vec<u8>,
    subs: &'a [u8],
}

fn not_canonic(name: &[u8]) -> MErr {
    let mut shown = vec![];
    crate::subs::push_quoted(name, &mut shown);
    MErr { code: codes::NOCANONICNAME, args: vec![shown] }
}

fn split_name(name: &[u8]) -> Option<Name<'_>> {
    let mut s = name;
    let (mut env, mut base) = (None, vec![]);
    if let [b'^', rest @ ..] = s {
        base.push(b'^');
        s = rest;
        let close = match s.first() {
            Some(b'|') => b'|',
            Some(b'[') => b']',
            _ => 0,
        };
        if close != 0 {
            let (v, n) = literal_at(&s[1..])?;
            env = Some(v);
            s = &s[1 + n..];
            if s.first() == Some(&b',') {
                s = &s[1 + literal_at(&s[1..])?.1..];
            }
            s = s.strip_prefix(&[close])?;
        }
    }
    let n = s.iter().position(|b| !b.is_ascii_alphanumeric() && *b != b'%').unwrap_or(s.len());
    let ident = &s[..n];
    if ident.is_empty() || ident[0].is_ascii_digit() || ident[1..].contains(&b'%') {
        return None;
    }
    base.extend_from_slice(ident);
    let subs = match &s[n..] {
        [] => &s[n..],
        [b'(', inner @ .., b')'] => inner,
        _ => return None,
    };
    if subs.is_empty() && n < s.len() { None } else { Some(Name { env, base, subs }) }
}

/// A number or string from the front of `s`, with its length in the text.
fn literal_at(s: &[u8]) -> Option<(Vec<u8>, usize)> {
    if matches!(s.first(), Some(b'"' | b'$')) {
        return string_at(s);
    }
    let n = number_at(s)?;
    Some((s[..n].to_vec(), n))
}

/// Length of a number without needless zeros. YottaDB is laxer here than `Num::parse_canonical`: any count of digits
/// is fine, and so is `1.`.
fn number_at(s: &[u8]) -> Option<usize> {
    let count = |from: usize| s[from..].iter().take_while(|b| b.is_ascii_digit()).count();
    let sign = s.starts_with(b"-") as usize;
    let whole = count(sign);
    let mut end = sign + whole;
    if s.get(end) == Some(&b'.') {
        let frac = count(end + 1);
        end += 1 + frac;
        if whole + frac == 0 || frac > 0 && s[end - 1] == b'0' {
            return None;
        }
    }
    match &s[sign..end] {
        [b'0'] => (sign == 0).then_some(end),
        [] | [b'0', ..] => None,
        _ => Some(end),
    }
}

/// Quoted text and $C() joined by `_`, but never two quoted texts in a row.
fn string_at(s: &[u8]) -> Option<(Vec<u8>, usize)> {
    let mut o = vec![];
    let mut i = 0;
    let mut quoted = false;
    loop {
        if s.get(i) == Some(&b'"') && !quoted {
            i += 1;
            loop {
                match (s.get(i)?, s.get(i + 1)) {
                    (b'"', Some(b'"')) => i += 1,
                    (b'"', _) => break,
                    _ => {}
                }
                o.push(s[i]);
                i += 1;
            }
            i += 1;
            quoted = true;
        } else if s.get(i) == Some(&b'$') {
            i += char_call(&s[i..], &mut o)?;
            quoted = false;
        } else {
            return None;
        }
        if s.get(i) != Some(&b'_') {
            return Some((o, i));
        }
        i += 1;
    }
}

/// `$C(1,2)`, also as $CHAR, $ZCH and $ZCHAR. Returns its length.
fn char_call(s: &[u8], out: &mut Vec<u8>) -> Option<usize> {
    let open = s.iter().position(|b| *b == b'(')?;
    let name = s[1..open].to_ascii_uppercase();
    if !matches!(&name[..], b"C" | b"CHAR" | b"ZCH" | b"ZCHAR") {
        return None;
    }
    let close = open + s[open..].iter().position(|b| *b == b')')?;
    for d in s[open + 1..close].split(|b| *b == b',') {
        if d.is_empty() || !d.iter().all(u8::is_ascii_digit) || d[0] == b'0' && d.len() > 1 {
            return None;
        }
        // codes above 255 are accepted and give nothing
        out.extend(std::str::from_utf8(d).ok().and_then(|d| d.parse::<u8>().ok()));
    }
    Some(close + 1)
}

/// Calls `f` with each subscript and returns how many there are.
fn each_subscript(mut s: &[u8], mut f: impl FnMut(i64, Vec<u8>)) -> Option<i64> {
    if s.is_empty() {
        return Some(0);
    }
    let mut n = 0;
    loop {
        let (v, len) = literal_at(s)?;
        n += 1;
        f(n, v);
        s = match &s[len..] {
            [] => return Some(n),
            [b',', rest @ ..] => rest,
            _ => return None,
        };
    }
}

pub fn qlength(name: &[u8]) -> Res<i64> {
    split_name(name).and_then(|n| each_subscript(n.subs, |_, _| {})).ok_or_else(|| not_canonic(name))
}

pub fn qsubscript(name: &[u8], n: i64) -> Res<Vec<u8>> {
    if n < -1 {
        let mut t = vec![];
        push_int(n, &mut t);
        return Err(MErr::with(codes::NOSUBSCRIPT, t));
    }
    let mut found = vec![];
    let parts = split_name(name).ok_or_else(|| not_canonic(name))?;
    each_subscript(parts.subs, |i, v| {
        if i == n {
            found = v
        }
    })
    .ok_or_else(|| not_canonic(name))?;
    Ok(match n {
        -1 => parts.env.unwrap_or_default(),
        0 => parts.base,
        _ => found,
    })
}
