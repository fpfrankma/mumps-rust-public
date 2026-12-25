//! A set of changes that lies over older data: one transaction level, or the part of the database not yet in its file.
use crate::range::Ranges;
use crate::{Bytes, SRes};
use std::collections::BTreeMap;
use std::ops::Bound::{Excluded, Included, Unbounded};

/// `dead` hides ranges of what lies below. `live` is on top of both, so a kill followed by sets inside it needs nothing
/// special.
#[derive(Default, Clone, Debug)]
pub struct Overlay {
    pub live: BTreeMap<Bytes, Bytes>,
    pub dead: Ranges,
}

/// What one commit does.
#[derive(Debug)]
pub enum Change {
    Set(Bytes, Bytes),
    Kill(Bytes, Bytes),
    Many(Overlay),
}

impl Overlay {
    pub fn is_empty(&self) -> bool { self.live.is_empty() && self.dead.is_empty() }

    pub fn set(&mut self, k: Bytes, v: Bytes) { self.live.insert(k, v); }

    pub fn kill(&mut self, lo: &[u8], hi: &[u8]) {
        remove_range(&mut self.live, lo, hi);
        self.dead.add(lo, hi);
    }

    /// `newer` happened after `self`.
    pub fn absorb(&mut self, newer: Overlay) {
        if self.is_empty() {
            *self = newer;
            return;
        }
        for (lo, hi) in newer.dead.iter() {
            self.kill(lo, hi);
        }
        if self.live.is_empty() { self.live = newer.live } else { self.live.extend(newer.live) }
    }

    /// Some(answer) if this layer decides it.
    pub fn get(&self, k: &[u8]) -> Option<Option<&Bytes>> {
        match self.live.get(k) {
            Some(v) => Some(Some(v)),
            None if self.dead.holding(k).is_some() => Some(None),
            None => None,
        }
    }

    /// First key in [lo, hi) of this layer over `below`. Also says how many hidden keys it had to step over.
    pub fn next(&self, lo: &[u8], hi: &[u8], mut below: impl FnMut(&[u8], &[u8]) -> SRes<Option<Bytes>>) -> SRes<(Option<Bytes>, u32)> {
        if lo >= hi {
            return Ok((None, 0));
        }
        let mine = first(&self.live, lo, hi);
        let lim = mine.unwrap_or(hi);
        let mut pos = self.dead.holding(lo).map_or(lo, |(_, e)| e);
        let mut steps = 0;
        while pos < lim {
            let Some(k) = below(pos, lim)? else { break };
            let Some((_, e)) = self.dead.holding(&k) else { return Ok((Some(k), steps)) };
            pos = e;
            steps += 1;
        }
        Ok((mine.map(|k| k.to_vec()), steps))
    }

    /// Last key in [lo, hi), likewise.
    pub fn prev(&self, lo: &[u8], hi: &[u8], mut below: impl FnMut(&[u8], &[u8]) -> SRes<Option<Bytes>>) -> SRes<(Option<Bytes>, u32)> {
        if lo >= hi {
            return Ok((None, 0));
        }
        let mine = last(&self.live, lo, hi);
        // Only keys above `mine` can beat it.
        let above = mine.map(crate::range::after);
        let from = above.as_deref().unwrap_or(lo);
        let mut end = hi;
        let mut steps = 0;
        while from < end {
            if let Some((s, e)) = self.dead.before(end) {
                if e >= end {
                    end = s;
                    continue;
                }
            }
            let Some(k) = below(from, end)? else { break };
            let Some((s, _)) = self.dead.holding(&k) else { return Ok((Some(k), steps)) };
            end = s;
            steps += 1;
        }
        Ok((mine.map(|k| k.to_vec()), steps))
    }
}

pub fn first<'a>(m: &'a BTreeMap<Bytes, Bytes>, lo: &[u8], hi: &[u8]) -> Option<&'a [u8]> {
    // The map would search for both ends.
    m.range::<[u8], _>((Included(lo), Unbounded)).next().map(|(k, _)| k.as_slice()).filter(|k| *k < hi)
}
pub fn last<'a>(m: &'a BTreeMap<Bytes, Bytes>, lo: &[u8], hi: &[u8]) -> Option<&'a [u8]> {
    m.range::<[u8], _>((Unbounded, Excluded(hi))).next_back().map(|(k, _)| k.as_slice()).filter(|k| *k >= lo)
}
pub fn remove_range(m: &mut BTreeMap<Bytes, Bytes>, lo: &[u8], hi: &[u8]) {
    if first(m, lo, hi).is_none() { return }
    let r: (std::ops::Bound<Bytes>, std::ops::Bound<Bytes>) = (Included(lo.to_vec()), Excluded(hi.to_vec()));
    m.extract_if(r, |_, _| true).for_each(drop);
}
