//! In-memory store: one ordered map for all globals.
use crate::engine::{Engine, NoLog, Tree};
use crate::overlay::{first, last, remove_range, Change};
use crate::{Bytes, SRes};
use std::collections::BTreeMap;

pub type MemStore = Engine<MemTree, NoLog>;

#[derive(Default)]
pub struct MemTree(BTreeMap<Bytes, Bytes>);

impl MemStore {
    pub fn new() -> MemStore { Engine::over(MemTree::default(), NoLog) }
}
impl Default for MemStore {
    fn default() -> MemStore { MemStore::new() }
}

impl Tree for MemTree {
    fn get(&self, k: &[u8]) -> SRes<Option<Bytes>> { Ok(self.0.get(k).cloned()) }
    fn next(&self, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> { Ok(first(&self.0, lo, hi).map(|k| k.to_vec())) }
    fn prev(&self, lo: &[u8], hi: &[u8]) -> SRes<Option<Bytes>> { Ok(last(&self.0, lo, hi).map(|k| k.to_vec())) }
    fn apply(&mut self, c: Change) {
        match c {
            Change::Set(k, v) => { self.0.insert(k, v); }
            Change::Kill(lo, hi) => remove_range(&mut self.0, &lo, &hi),
            Change::Many(o) => {
                for (lo, hi) in o.dead.iter() {
                    remove_range(&mut self.0, lo, hi);
                }
                self.0.extend(o.live);
            }
        }
    }
}
