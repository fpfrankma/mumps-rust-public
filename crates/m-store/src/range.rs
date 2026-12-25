//! Flat keys and sets of key ranges.
//!
//! All globals share one key space: name, a zero byte, then the subscripts' key. Names hold no zero byte, so a global is
//! one contiguous range and `^A` sorts before `^AB`.
use std::collections::BTreeMap;
use std::ops::Bound::{Excluded, Included, Unbounded};

pub fn flat(name: &[u8], key: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(name.len() + key.len() + 2);
    v.extend_from_slice(name);
    v.push(0);
    v.extend_from_slice(key);
    v
}

/// The first key after `k` itself, so `k`'s first possible child.
pub fn after(k: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(k.len() + 1);
    v.extend_from_slice(k);
    v.push(0);
    v
}

/// The first key after `p` and everything that starts with `p`. Flat keys hold a zero byte, so there always is one.
pub fn after_tree(p: &[u8]) -> Vec<u8> {
    let mut v = p.to_vec();
    to_after_tree(&mut v);
    v
}
pub fn to_after_tree(v: &mut Vec<u8>) {
    while let Some(b) = v.pop() {
        if b < 0xFF { return v.push(b + 1) }
    }
    v.extend_from_slice(END);
}

/// Above every flat key: names are ASCII.
pub const END: &[u8] = &[0xFF; 8];

/// Half-open ranges that neither overlap nor touch, by start.
#[derive(Default, Clone, Debug)]
pub struct Ranges(BTreeMap<Vec<u8>, Vec<u8>>);

impl Ranges {
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn len(&self) -> usize { self.0.len() }
    pub fn iter(&self) -> impl Iterator<Item = (&Vec<u8>, &Vec<u8>)> { self.0.iter() }

    /// The range that holds `k`.
    pub fn holding(&self, k: &[u8]) -> Option<(&[u8], &[u8])> {
        let (lo, hi) = self.0.range::<[u8], _>((Unbounded, Included(k))).next_back()?;
        (hi.as_slice() > k).then_some((lo, hi))
    }
    /// The last range that starts before `k`.
    pub fn before(&self, k: &[u8]) -> Option<(&[u8], &[u8])> {
        self.0.range::<[u8], _>((Unbounded, Excluded(k))).next_back().map(|(a, b)| (a.as_slice(), b.as_slice()))
    }
    /// The first range that starts at or after `k`.
    pub fn from(&self, k: &[u8]) -> Option<(&[u8], &[u8])> {
        self.0.range::<[u8], _>((Included(k), Unbounded)).next().map(|(a, b)| (a.as_slice(), b.as_slice()))
    }
    /// The parts that lie in [lo, hi).
    pub fn within<'a>(&'a self, lo: &'a [u8], hi: &'a [u8]) -> impl Iterator<Item = (&'a [u8], &'a [u8])> {
        let head = self.before(lo).filter(|(_, e)| *e > lo).map(|(_, e)| (lo, e.min(hi)));
        let rest = (lo < hi).then(|| self.0.range::<[u8], _>((Included(lo), Excluded(hi)))).into_iter().flatten();
        head.into_iter().filter(move |_| lo < hi).chain(rest.map(move |(a, b)| (a.as_slice(), b.as_slice().min(hi))))
    }

    pub fn add(&mut self, lo: &[u8], hi: &[u8]) {
        if lo >= hi {
            return;
        }
        let (mut start, mut end) = (None, hi.to_vec());
        if let Some((a, b)) = self.0.range::<[u8], _>((Unbounded, Included(lo))).next_back() {
            if b.as_slice() >= hi {
                return;
            }
            if b.as_slice() >= lo {
                start = Some(a.clone());
            }
        }
        let start = start.unwrap_or_else(|| lo.to_vec());
        while let Some((a, b)) = self.0.range::<[u8], _>((Excluded(start.as_slice()), Included(end.as_slice()))).next() {
            let a = a.clone();
            if *b > end {
                end = b.clone();
            }
            self.0.remove(&a);
        }
        self.0.insert(start, end);
    }
}

#[cfg(test)]
mod tests {
    use super::Ranges;

    /// Against a plain row of flags, one for each one-byte key.
    #[test]
    fn like_a_row_of_flags() {
        let mut x = 1u32;
        let mut r = move |n: u32| { x = x.wrapping_mul(1_103_515_245).wrapping_add(12345); (x >> 16) % n };
        for _ in 0..3000 {
            let (mut set, mut flags) = (Ranges::default(), [false; 40]);
            for _ in 0..r(12) {
                let (lo, hi) = (r(40) as u8, r(40) as u8);
                set.add(&[lo], &[hi]);
                for i in lo..hi { flags[i as usize] = true }
            }
            for i in 0..40u8 { assert_eq!(set.holding(&[i]).is_some(), flags[i as usize]) }
            let v: Vec<_> = set.iter().map(|(a, b)| (a[0], b[0])).collect();
            assert!(v.windows(2).all(|w| w[0].1 < w[1].0) && v.iter().all(|x| x.0 < x.1), "{v:?}");
            let (lo, hi) = (r(40) as u8, r(40) as u8);
            let mut inside = [false; 40];
            for (a, b) in set.within(&[lo], &[hi]) { for i in a[0]..b[0] { inside[i as usize] = true } }
            for i in 0..40u8 { assert_eq!(inside[i as usize], flags[i as usize] && lo <= i && i < hi) }
        }
    }
}
