//! A stand-in for `m_value::subs` with the same properties: text between a mark and a zero byte.
#![allow(dead_code)]
pub mod model;
pub fn sub(s: &str) -> Vec<u8> { [b"\x02", s.as_bytes(), b"\x00"].concat() }
pub fn key(subs: &[&str]) -> Vec<u8> { subs.iter().flat_map(|s| sub(s)).collect() }
pub fn one_sub(k: &[u8]) -> usize { k.iter().position(|b| *b == 0).map_or(k.len(), |i| i + 1) }

/// Small and fast (xorshift*), so that a seed gives the same run everywhere.
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Rng { Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1) }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 16
    }
    pub fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
}
