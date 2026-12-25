//! Keys read ahead, so that a program that walks through a global does not search from the top at every step.
//!
//! Only from data that does not change while it has the same `id`. What lies over that data (commits not yet in the file, the
//! levels of a transaction) is still looked at in every step, so nothing that a program does can make these keys wrong.
use crate::{Bytes, SRes};
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Keys read at once: `FIRST` from the second step of a walk on, then twice as many each time.
const FIRST: usize = 4;
const MOST: usize = 64;
/// Walks that a thread can have under way: a loop in a loop, or one that looks into other globals.
const WALKS: usize = 4;

/// A name for data that will not change.
pub fn new_id() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Relaxed) + 1
}

/// The keys that follow `from` without a gap: forwards those at or after it, backwards those before it, nearest first.
#[derive(Default)]
struct Walk {
    id: u64,
    back: bool,
    from: Bytes,
    keys: Vec<u8>,
    ends: Vec<usize>,
    /// There is nothing behind the last key.
    all: bool,
    /// The key given last, and how many times one was given since the keys were read.
    at: usize,
    given: usize,
    /// Single steps since the walk began, and how many there must be before keys are read ahead.
    steps: usize,
    wait: usize,
    used: u64,
}

impl Walk {
    fn key(&self, i: usize) -> &[u8] { &self.keys[if i == 0 { 0 } else { self.ends[i - 1] }..self.ends[i]] }
    fn passed(&self, i: usize, bound: &[u8]) -> bool { if self.back { self.key(i) >= bound } else { self.key(i) < bound } }

    /// The place of the first key from `bound` on; the number of keys if there is none. None if it is not known.
    fn find(&self, bound: &[u8]) -> Option<usize> {
        if if self.back { bound > self.from.as_slice() } else { bound < self.from.as_slice() } { return None }
        let n = self.ends.len();
        if n == 0 || self.passed(n - 1, bound) { return self.all.then_some(n) }
        let mut i = if self.at > 0 && self.passed(self.at - 1, bound) { self.at } else { 0 };
        while self.passed(i, bound) { i += 1 }
        Some(i)
    }
    /// Is `bound` where a program goes on that was given the key at `at`? That is behind the key, or behind everything
    /// under one of the nodes above it; backwards, before one of these.
    fn goes_on(&self, bound: &[u8]) -> bool {
        if self.at >= self.ends.len() { return false }
        let (k, n) = (self.key(self.at), bound.len());
        if self.back { return k.starts_with(bound) }
        match bound.split_last() {
            Some((0, up)) if up == k => true,
            Some((b, up)) => n <= k.len() && up == &k[..n - 1] && k[n - 1].checked_add(1) == Some(*b),
            None => false,
        }
    }
    /// How many keys to read now that the program goes on behind them. One search costs as much as reading four keys, so that
    /// is what must have been saved. Where few keys were of use, because most lay under the nodes it went to, it takes a while
    /// until the next try.
    fn more(&mut self) -> usize {
        let n = self.ends.len();
        if n > 1 {
            if self.given * 4 > n + 3 {
                self.wait = 1;
                return (n * 2).clamp(FIRST, MOST);
            }
            (self.steps, self.wait) = (0, (self.wait * 4).min(MOST));
            return 1;
        }
        self.steps += 1;
        if self.steps >= self.wait { FIRST } else { 1 }
    }
}

thread_local! { static WALKS_HERE: RefCell<([Walk; WALKS], u64)> = RefCell::default(); }

/// The first key in [lo, hi) of the data called `id`, or the last one. `read` is given a bound, a number, and what to call with
/// each key: so many keys from the bound on, or going back from it.
pub fn near(id: u64, lo: &[u8], hi: &[u8], back: bool, read: impl FnOnce(&[u8], usize, &mut dyn FnMut(&[u8])) -> SRes<()>) -> SRes<Option<Bytes>> {
    if lo >= hi { return Ok(None) }
    let bound = if back { hi } else { lo };
    WALKS_HERE.with_borrow_mut(|(walks, clock)| {
        *clock += 1;
        let known = |w: &Walk| w.id == id && w.back == back;
        let hit = walks.iter().enumerate().filter(|(_, w)| known(w)).find_map(|(n, w)| Some((n, w.find(bound)?)));
        let (n, i) = match hit {
            Some(h) => h,
            None => {
                let on = walks.iter().position(|w| known(w) && w.goes_on(bound));
                let n = on.unwrap_or_else(|| (0..WALKS).min_by_key(|n| walks[*n].used).unwrap_or(0));
                let w = &mut walks[n];
                let count = if on.is_some() { w.more() } else { (w.steps, w.wait) = (0, 1); 1 };
                // Until the reading is done these keys belong to nothing.
                w.id = 0;
                w.keys.clear();
                w.ends.clear();
                read(bound, count, &mut |k| {
                    w.keys.extend_from_slice(k);
                    w.ends.push(w.keys.len());
                })?;
                w.from.clear();
                w.from.extend_from_slice(bound);
                (w.id, w.back, w.all, w.given) = (id, back, w.ends.len() < count, 0);
                (n, 0)
            }
        };
        let w = &mut walks[n];
        (w.at, w.used) = (i, *clock);
        w.given += 1;
        if i == w.ends.len() { return Ok(None) }
        let k = w.key(i);
        Ok((if back { k >= lo } else { k < hi }).then(|| k.to_vec()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::range::after_tree;
    use std::cell::Cell;
    use std::collections::BTreeSet;

    /// Searches and keys read for each step of a walk along `tops` nodes with `below` nodes under each.
    fn cost(tops: u32, below: u32, back: bool) -> (f64, f64) {
        let name = |i: u32| format!("G\0{i:05}\0").into_bytes();
        let nodes: BTreeSet<Bytes> = (0..tops).flat_map(|i| (0..=below).map(move |j| if j == 0 { name(i) } else { [name(i), format!("{j:05}\0").into()].concat() })).collect();
        let (searches, keys, id) = (Cell::new(0), Cell::new(0), new_id());
        let (mut lo, mut hi, mut steps) = (b"G\0\0".to_vec(), b"G\x01".to_vec(), 0);
        while let Some(k) = near(id, &lo, &hi, back, |bound, n, give| {
            searches.set(searches.get() + 1);
            let all: Box<dyn Iterator<Item = &Bytes>> = if back { Box::new(nodes.range(..bound.to_vec()).rev()) } else { Box::new(nodes.range(bound.to_vec()..)) };
            all.take(n).for_each(|k| { keys.set(keys.get() + 1); give(k) });
            Ok(())
        }).unwrap() {
            assert!(k.starts_with(&name(if back { tops - 1 - steps } else { steps })));
            steps += 1;
            if back { hi = k[..8].to_vec() } else { lo = after_tree(&k[..8]) }
        }
        assert_eq!(steps, tops);
        (searches.get() as f64 / steps as f64, keys.get() as f64 / steps as f64)
    }

    #[test]
    fn few_searches_and_few_keys_in_vain() {
        for back in [false, true] {
            // Nothing to skip, or little: many steps for one search.
            for below in [0, 1] {
                let (searches, keys) = cost(5000, below, back);
                assert!(searches < 0.05 && keys < 1.1 * (below + 1) as f64, "{below} below: {searches} searches, {keys} keys");
            }
            // Much to skip: hardly more than one search and one key for each step, as if nothing were read ahead.
            for below in [30, 1000] {
                let (searches, keys) = cost(300, below, back);
                assert!(searches <= 1.01 && keys < 1.3, "{below} below: {searches} searches, {keys} keys");
            }
        }
    }
}
