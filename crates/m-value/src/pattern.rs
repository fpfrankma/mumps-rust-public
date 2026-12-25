//! Pattern match (`?`).
//!
//! A match keeps the set of all positions reachable so far, as ranges, and moves the whole set over one item at a time.
//! Nothing is ever tried twice, so `.E1"a".E1"a".E` on a long string costs a few passes over it, not a search tree.
//!
//! # A repeated group that forgets its length
//!
//! In YottaDB `"aaaaa"?2.(2L)` is true, though five letters are not a number of pairs: a group with one code or
//! literal in it, repeated once or more without a limit, becomes that item with only the minimum kept, here `4.L`.
//! `.(2L)`, `2.4(2L)` and `2.(1L1L)` do count pairs. `Pattern::joined` does the same,
//! because programs are compared with YottaDB. `parse` calls it; whoever builds a `Pattern` in another way must call it once, on the whole pattern.
use crate::err::{codes, MErr};
use crate::Res;

#[derive(Clone, PartialEq, Debug)]
pub enum PatItem {
    /// Codes such as A, N, U in upper case; any of them matches one character. `not` is the apostrophe form, which
    /// YottaDB refuses, so `parse` never sets it.
    Class { codes: Vec<u8>, not: bool },
    Lit(Vec<u8>),
    Alt(Vec<Pattern>),
}
/// Items with how often each may repeat. `None` as the maximum means no limit.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Pattern(pub Vec<(u32, Option<u32>, PatItem)>);

/// Groups inside groups; YottaDB's own limit is about 50.
const MAX_DEPTH: u32 = 50;

/// Reads a pattern from the front of `src` and returns how many bytes it used.
pub fn parse(src: &[u8]) -> Res<(Pattern, usize)> {
    let (p, used) = parse_at(src, 0, 0)?;
    Ok((p.joined(), used))
}

impl Pattern {
    /// The pattern as YottaDB sees it, with neighbours joined where it does so. Call it once per pattern as written: a
    /// second call could join what YottaDB leaves apart.
    pub fn joined(self) -> Pattern {
        let mut items = Items::new();
        for (min, max, item) in self.0 {
            let item = match item {
                PatItem::Alt(alts) => PatItem::Alt(alts.into_iter().map(Pattern::joined).collect()),
                PatItem::Class { mut codes, not } => {
                    codes.sort_unstable();
                    codes.dedup();
                    PatItem::Class { codes, not }
                }
                lit => lit,
            };
            add(&mut items, min, max, item);
        }
        if items.is_empty() {
            items.push((1, Some(1), PatItem::Lit(vec![])));
        }
        Pattern(items)
    }
}

fn parse_at(src: &[u8], start: usize, depth: u32) -> Res<(Pattern, usize)> {
    let mut i = start;
    let mut items = vec![];
    while let Some(b'0'..=b'9' | b'.') = src.get(i) {
        let min = count(src, &mut i);
        let max = if src.get(i) == Some(&b'.') {
            i += 1;
            count(src, &mut i)
        } else {
            min
        };
        let min = min.unwrap_or(0);
        if max.is_some_and(|m| m < min) {
            return Err(MErr::new(codes::PATUPPERLIM));
        }
        let item = match src.get(i) {
            Some(c) if c.is_ascii_alphabetic() => class(src, &mut i)?,
            Some(b'"') => literal(src, &mut i)?,
            Some(b'(') => group(src, &mut i, depth)?,
            _ => return Err(MErr::new(codes::PATCLASS)),
        };
        items.push((min, max, item));
    }
    if items.is_empty() { Err(MErr::new(codes::PATCODE)) } else { Ok((Pattern(items), i)) }
}

type Items = Vec<(u32, Option<u32>, PatItem)>;

/// Appends an item, first joining it with its neighbour or its only content where YottaDB does. Apart from the group
/// that forgets its length, this never changes what matches; it decides which groups count as having one item.
fn add(items: &mut Items, min: u32, max: Option<u32>, item: PatItem) {
    let times = |a: Option<u32>, b: Option<u32>| Some(a?.saturating_mul(b?));
    match item {
        PatItem::Lit(l) if l.is_empty() => {}
        PatItem::Alt(mut alts) if alts.len() == 1 && alts[0].0.len() == 1 && min > 0 => {
            let (a, b, inner) = alts[0].0.remove(0);
            let simple = !matches!(inner, PatItem::Alt(_)) && (max.is_none() || max == Some(min));
            if simple || (a, b) == (1, Some(1)) {
                items.push((min.saturating_mul(a), times(max, b), inner));
            } else {
                items.push((min, max, PatItem::Alt(vec![Pattern(vec![(a, b, inner)])])));
            }
        }
        item => {
            let joins = matches!(item, PatItem::Lit(_)) || max != Some(min) || min == 0;
            match items.last_mut() {
                Some((a, b, last)) if joins && *last == item && !matches!(item, PatItem::Alt(_)) => {
                    *a = a.saturating_add(min);
                    *b = b.zip(max).map(|(b, m)| b.saturating_add(m));
                }
                _ => items.push((min, max, item)),
            }
        }
    }
}

fn count(src: &[u8], i: &mut usize) -> Option<u32> {
    let from = *i;
    let mut n = 0u32;
    while let Some(c @ b'0'..=b'9') = src.get(*i) {
        n = n.saturating_mul(10).saturating_add((c - b'0') as u32);
        *i += 1;
    }
    (*i > from).then_some(n)
}

fn class(src: &[u8], i: &mut usize) -> Res<PatItem> {
    let mut codes = vec![];
    while let Some(c) = src.get(*i).map(u8::to_ascii_uppercase).filter(u8::is_ascii_uppercase) {
        // B to X without a meaning are free for site-defined codes: allowed, but nothing matches them
        if c > b'X' {
            return Err(MErr::new(codes::PATCLASS));
        }
        codes.push(c);
        *i += 1;
    }
    Ok(PatItem::Class { codes, not: false })
}

fn literal(src: &[u8], i: &mut usize) -> Res<PatItem> {
    let mut lit = vec![];
    *i += 1;
    loop {
        match (src.get(*i), src.get(*i + 1)) {
            (Some(b'"'), Some(b'"')) => *i += 1,
            (Some(b'"'), _) => break,
            (None, _) => return Err(MErr::new(codes::PATLIT)),
            _ => {}
        }
        lit.push(src[*i]);
        *i += 1;
    }
    *i += 1;
    Ok(PatItem::Lit(lit))
}

fn group(src: &[u8], i: &mut usize, depth: u32) -> Res<PatItem> {
    if depth == MAX_DEPTH {
        return Err(MErr::new(codes::PATMAXLEN));
    }
    let mut alts = vec![];
    loop {
        let (p, end) = parse_at(src, *i + 1, depth + 1)?;
        alts.push(p);
        *i = end;
        match src.get(end) {
            Some(b',') => {}
            Some(b')') => break,
            None => return Err(MErr::new(codes::COMMAORRPAREXP)),
            _ => return Err(MErr::new(codes::PATCODE)),
        }
    }
    *i += 1;
    Ok(PatItem::Alt(alts))
}

const C: u8 = 1;
const N: u8 = 2;
const P: u8 = 4;
const L: u8 = 8;
const U: u8 = 16;

/// Which codes each byte belongs to, as YottaDB has it in M mode: Latin-1 letters count, 170 and 186 are lower case.
static CLASS: [u8; 256] = {
    let mut t = [P; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = match i as u8 {
            0..=31 | 127..=159 | 255 => C,
            b'0'..=b'9' => N,
            b'A'..=b'Z' | 192..=207 | 209..=221 => U,
            b'a'..=b'z' | 170 | 186 | 223..=239 | 241..=253 => L,
            _ => P,
        };
        i += 1;
    }
    t
};

fn mask(codes: &[u8], not: bool) -> u8 {
    let m = codes.iter().fold(0, |m, c| {
        m | match c {
            b'A' => L | U,
            b'C' => C,
            b'E' => 0xFF,
            b'L' => L,
            b'N' => N,
            b'P' => P,
            b'U' => U,
            _ => 0,
        }
    });
    if not { !m } else { m }
}

/// Reachable positions as inclusive ranges, in order, with gaps between them.
type Set = Vec<(usize, usize)>;

fn push(set: &mut Set, lo: usize, hi: usize) {
    match set.last_mut() {
        Some(l) if lo <= l.1 + 1 => l.1 = l.1.max(hi),
        _ => set.push((lo, hi)),
    }
}
fn union(mut a: Set, mut b: Set) -> Set {
    if a.is_empty() {
        return b;
    }
    a.append(&mut b);
    a.sort_unstable();
    let mut o = Set::with_capacity(a.len());
    for (lo, hi) in a {
        push(&mut o, lo, hi)
    }
    o
}
pub fn matches(p: &Pattern, s: &[u8]) -> bool {
    // Most patterns keep to one range of positions, which needs no memory.
    let (mut lo, mut hi) = (0, 0);
    for (i, item) in p.0.iter().enumerate() {
        match one_range(item, s, lo, hi) {
            Step::To(l, h) => (lo, hi) = (l, h),
            Step::Fail => return false,
            Step::Many => return walk(&p.0[i..], s, vec![(lo, hi)]).last().is_some_and(|r| r.1 == s.len()),
        }
    }
    hi == s.len()
}

/// Like `matches`, but a code that means nothing, such as `B`, is the error PATNOTFOUND when the match gets to it. A string
/// whose length alone rules out a match never gets that far, nor does one that matches in another way. Known difference:
/// `"a"?1A.B` is false in YottaDB and an error here.
pub fn try_matches(p: &Pattern, s: &[u8]) -> Res<bool> {
    if !p.has_unknown() {
        return Ok(matches(p, s));
    }
    let (min, max) = p.lengths();
    if s.len() < min || max.is_some_and(|m| s.len() > m) {
        return Ok(false);
    }
    let mut set = vec![(0, 0)];
    let mut later = None;
    for item in &p.0 {
        if set.is_empty() {
            break;
        }
        match (&item.2, unknown(&item.2)) {
            (PatItem::Class { .. }, Some(c)) => return Err(MErr::with(codes::PATNOTFOUND, c)),
            (_, Some(c)) if later.is_none() => later = Some(c),
            _ => {}
        }
        set = walk(std::slice::from_ref(item), s, set);
    }
    match later {
        Some(c) if !set.last().is_some_and(|r| r.1 == s.len()) => Err(MErr::with(codes::PATNOTFOUND, c)),
        _ => Ok(set.last().is_some_and(|r| r.1 == s.len())),
    }
}
/// The codes of the first class in here that no character belongs to.
fn unknown(item: &PatItem) -> Option<Vec<u8>> {
    match item {
        PatItem::Class { codes, not } => (mask(codes, *not) == 0).then(|| codes.clone()),
        PatItem::Lit(_) => None,
        PatItem::Alt(alts) => alts.iter().flat_map(|p| &p.0).find_map(|i| unknown(&i.2)),
    }
}
impl Pattern {
    /// Is there a class that no character belongs to? Then `matches` is not enough, see `try_matches`.
    pub fn has_unknown(&self) -> bool {
        self.0.iter().any(|i| unknown(&i.2).is_some())
    }
    /// The shortest and the longest string that can match; no longest one if there is no limit.
    fn lengths(&self) -> (usize, Option<usize>) {
        let mut all = (0usize, Some(0usize));
        for (min, max, item) in &self.0 {
            let (a, b) = match item {
                PatItem::Class { .. } => (1, Some(1)),
                PatItem::Lit(l) => (l.len(), Some(l.len())),
                PatItem::Alt(alts) => {
                    let each = alts.iter().map(Pattern::lengths);
                    each.reduce(|x, y| (x.0.min(y.0), x.1.zip(y.1).map(|(m, n)| m.max(n)))).unwrap_or((0, Some(0)))
                }
            };
            let most = max.map(|m| m as usize).zip(b).map(|(m, b)| m.saturating_mul(b));
            all = (all.0.saturating_add(a.saturating_mul(*min as usize)), all.1.zip(most).map(|(x, y)| x.saturating_add(y)));
        }
        all
    }
}

enum Step {
    To(usize, usize),
    Fail,
    /// The result may be more than one range.
    Many,
}

fn one_range((min, max, item): &(u32, Option<u32>, PatItem), s: &[u8], lo: usize, hi: usize) -> Step {
    let (min, max) = (*min as usize, max.map_or(usize::MAX, |m| m as usize));
    match item {
        PatItem::Class { codes, not } => {
            let m = mask(codes, *not);
            one_run(s, lo, hi, min, max, m == 0xFF, |b| CLASS[b as usize] & m != 0)
        }
        PatItem::Lit(l) if l.is_empty() => Step::To(lo, hi),
        PatItem::Lit(l) if l.len() == 1 => one_run(s, lo, hi, min, max, false, |b| b == l[0]),
        PatItem::Lit(l) if lo == hi && min == max => {
            // a huge count fails at the first missing copy
            let n = s[lo..].chunks_exact(l.len()).take(min).take_while(|c| c == l).count();
            if n == min { Step::To(lo + n * l.len(), lo + n * l.len()) } else { Step::Fail }
        }
        _ => Step::Many,
    }
}

/// `min` to `max` characters that are `ok`, from every position in `lo..=hi`.
fn one_run(s: &[u8], lo: usize, hi: usize, min: usize, max: usize, all: bool, ok: impl Fn(u8) -> bool) -> Step {
    let limit = hi.saturating_add(max).min(s.len()); // no need to look further
    let mut found = None;
    let mut a = lo;
    while a <= hi {
        let end = if all { limit } else { s[a..limit].iter().position(|b| !ok(*b)).map_or(limit, |n| a + n) };
        if end - a >= min {
            let (from, to) = (a + min, hi.min(end).saturating_add(max).min(end));
            found = match found {
                None => Some((from, to)),
                Some((first, last)) if from <= last + 1 => Some((first, to.max(last))),
                _ => return Step::Many,
            };
        }
        a = end + 1;
    }
    found.map_or(Step::Fail, |(from, to)| Step::To(from, to))
}

fn walk(items: &[(u32, Option<u32>, PatItem)], s: &[u8], mut set: Set) -> Set {
    for (min, max, item) in items {
        if set.is_empty() {
            break;
        }
        let (min, max) = (*min as usize, max.map_or(usize::MAX, |m| m as usize));
        set = match item {
            PatItem::Class { codes, not } => {
                let m = mask(codes, *not);
                runs(s, &set, min, max, |b| CLASS[b as usize] & m != 0)
            }
            PatItem::Lit(l) if l.is_empty() => set,
            PatItem::Lit(l) if l.len() == 1 => runs(s, &set, min, max, |b| b == l[0]),
            PatItem::Lit(l) => copies(s, set, min, max, l),
            PatItem::Alt(alts) => repeat(alts, s, set, min, max),
        };
    }
    set
}

/// `min` to `max` characters that are `ok`, from every position in `set`. No byte is looked at twice, nor any that is
/// too far away to matter: inside a repeated group this runs once per round.
fn runs(s: &[u8], set: &Set, min: usize, max: usize, ok: impl Fn(u8) -> bool) -> Set {
    let mut out = Set::with_capacity(set.len());
    let mut end = 0; // the bytes from the current position up to here are ok
    let mut closed = false; // and the one here is not
    for &(lo, hi) in set {
        let limit = hi.saturating_add(max).min(s.len());
        let mut a = lo;
        while a <= hi {
            if a > end {
                (end, closed) = (a, false);
            }
            while !closed && end < limit {
                if ok(s[end]) {
                    end += 1;
                } else {
                    closed = true;
                }
            }
            if end - a >= min {
                push(&mut out, a + min, hi.min(end).saturating_add(max).min(end));
            }
            a = end + 1;
        }
    }
    out
}

/// `min` to `max` copies of `l` (two bytes or more), from every position in `set`.
fn copies(s: &[u8], set: Set, min: usize, max: usize, l: &[u8]) -> Set {
    let found = occurrences(s, &set, l, max > 1);
    if max <= 1 {
        let mut once = Set::with_capacity(found.len());
        for a in found {
            push(&mut once, a + l.len(), a + l.len());
        }
        return match (min, max) {
            (0, 0) => set,
            (0, _) => union(set, once),
            _ => once,
        };
    }
    // How many copies follow each position, from the back; then per position the ends it reaches lie `l.len()` apart
    // and are counted as a sum of steps, so overlapping stretches cost nothing extra.
    let w = l.len();
    let mut reps = vec![0usize; s.len() + 1];
    for &a in found.iter().rev() {
        reps[a] = 1 + reps[a + w];
    }
    let mut diff = vec![0i32; s.len() + 1 + w];
    for a in set.iter().flat_map(|r| r.0..=r.1) {
        if reps[a] >= min {
            diff[a + w * min] += 1;
            diff[a + w * (reps[a].min(max) + 1)] -= 1;
        }
    }
    let mut out = vec![];
    for i in 0..=s.len() {
        if i >= w {
            diff[i] += diff[i - w];
        }
        if diff[i] > 0 {
            push(&mut out, i, i);
        }
    }
    out
}

/// Where `l` starts, among the positions of `set`, or anywhere from its first one on if `beyond`.
fn occurrences(s: &[u8], set: &Set, l: &[u8], beyond: bool) -> Vec<usize> {
    let (first, last) = (set[0].0, if beyond { s.len() } else { set[set.len() - 1].1 });
    let to = (last + l.len()).min(s.len());
    // Knuth-Morris-Pratt: long literals of one repeated letter would make a plain search quadratic.
    let mut back = vec![0usize; l.len()];
    let mut k = 0;
    for i in 1..l.len() {
        while k > 0 && l[i] != l[k] {
            k = back[k - 1];
        }
        k += (l[i] == l[k]) as usize;
        back[i] = k;
    }
    let (mut out, mut k, mut r) = (vec![], 0, 0);
    for i in first..to {
        while k > 0 && (k == l.len() || s[i] != l[k]) {
            k = back[k - 1];
        }
        k += (s[i] == l[k]) as usize;
        if k == l.len() {
            let a = i + 1 - k;
            while !beyond && set[r].1 < a {
                r += 1;
            }
            if beyond || set[r].0 <= a {
                out.push(a);
            }
        }
    }
    out
}

/// `min` to `max` rounds of any of `alts`.
fn repeat(alts: &[Pattern], s: &[u8], set: Set, min: usize, max: usize) -> Set {
    let round = |from: &Set| alts.iter().fold(vec![], |all, p| union(all, walk(&p.0, s, from.clone())));
    let mut cur = set;
    for _ in 0..min {
        let next = round(&cur);
        // the same set again: more rounds change nothing
        if next == cur {
            break;
        }
        cur = next;
        if cur.is_empty() {
            return cur;
        }
    }
    if min >= max {
        return cur;
    }
    // A position reached in fewer rounds can do all that it could do later, so only new positions go on.
    let mut seen = vec![false; s.len() + 1];
    let mut first = true;
    for _ in min..max.saturating_add(1) {
        if !first {
            cur = round(&cur);
        }
        first = false;
        let mut new = vec![];
        for i in cur.iter().flat_map(|r| r.0..=r.1) {
            if !seen[i] {
                seen[i] = true;
                push(&mut new, i, i);
            }
        }
        if new.is_empty() {
            break;
        }
        cur = new;
    }
    let mut all = vec![];
    for (i, _) in seen.iter().enumerate().filter(|x| *x.1) {
        push(&mut all, i, i);
    }
    all
}
