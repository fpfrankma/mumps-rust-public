//! The store as one would write it without caring about speed: a sorted map of names and subscript lists, and a copy of
//! it for each transaction level.
#![allow(dead_code)]
use super::{one_sub, Rng};
use m_store::{Store, StoreErr};
use std::collections::BTreeMap;

pub type Subs = Vec<Vec<u8>>;
type Node = (Vec<u8>, Subs);

#[derive(Clone, Debug)]
pub enum Op {
    Get(Node), Set(Node, Vec<u8>), Kill(Node), KillNode(Node), Data(Node), Add(Node),
    /// The level's parent and the subscript to move from.
    Order(Node, Vec<u8>, bool), Query(Node, bool), Name(Vec<u8>, bool),
    Start, Commit, Rollback(u32),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out { Done, Val(Option<Vec<u8>>), Data(u8), Node(Option<(Subs, Vec<u8>)>), Level(u32) }

pub fn enc(s: &Subs) -> Vec<u8> { s.iter().flat_map(|x| [b"\x02", x.as_slice(), b"\x00"].concat()).collect() }
fn dec(mut k: &[u8]) -> Subs {
    let mut v = vec![];
    while !k.is_empty() {
        let n = one_sub(k);
        v.push(k[1..n - 1].to_vec());
        k = &k[n..];
    }
    v
}
fn plus_one(v: Option<&[u8]>) -> Vec<u8> {
    let n: u64 = v.and_then(|v| std::str::from_utf8(v).ok()?.parse().ok()).unwrap_or(0);
    (n + 1).to_string().into_bytes()
}

pub fn real<S: Store + ?Sized>(s: &S, job: u32, op: &Op) -> Result<Out, StoreErr> {
    Ok(match op {
        Op::Get((n, k)) => Out::Val(s.get(job, n, &enc(k))?),
        Op::Set((n, k), v) => { s.set(job, n, &enc(k), v)?; Out::Done }
        Op::Kill((n, k)) => { s.kill(job, n, &enc(k))?; Out::Done }
        Op::KillNode((n, k)) => { s.kill_node(job, n, &enc(k))?; Out::Done }
        Op::Data((n, k)) => Out::Data(s.data(job, n, &enc(k))?),
        Op::Add((n, k)) => Out::Val(Some(s.update(job, n, &enc(k), &mut |o| plus_one(o))?)),
        Op::Order((n, k), from, back) => {
            let from = if from.is_empty() { vec![] } else { enc(&vec![from.clone()]) };
            Out::Val(s.order(job, n, &enc(k), &from, *back)?.map(|r| dec(&r).remove(0)))
        }
        Op::Query((n, k), back) => Out::Node(s.query(job, n, &enc(k), *back)?.map(|(k, v)| (dec(&k), v))),
        Op::Name(n, back) => Out::Val(s.order_name(job, n, *back)?),
        Op::Start => { s.t_start(job)?; Out::Level(s.t_level(job)) }
        Op::Commit => { s.t_commit(job)?; Out::Level(s.t_level(job)) }
        Op::Rollback(l) => { s.t_rollback(job, *l)?; Out::Level(s.t_level(job)) }
    })
}

#[derive(Default, Clone, Debug)]
pub struct Model { pub now: BTreeMap<Node, Vec<u8>>, pub saved: Vec<BTreeMap<Node, Vec<u8>>> }

impl Model {
    pub fn run(&mut self, op: &Op) -> Out {
        let below = |x: &Node, top: &Node| x.0 == top.0 && x.1.starts_with(&top.1);
        match op {
            Op::Get(k) => Out::Val(self.now.get(k).cloned()),
            Op::Set(k, v) => { self.now.insert(k.clone(), v.clone()); Out::Done }
            Op::Kill(k) => { self.now.retain(|x, _| !below(x, k)); Out::Done }
            Op::KillNode(k) => { self.now.remove(k); Out::Done }
            Op::Data(k) => Out::Data(self.now.contains_key(k) as u8 + 10 * self.now.keys().any(|x| below(x, k) && x != k) as u8),
            Op::Add(k) => {
                let v = plus_one(self.now.get(k).map(|v| v.as_slice()));
                self.now.insert(k.clone(), v.clone());
                Out::Val(Some(v))
            }
            Op::Order(top, from, back) => {
                let level = self.now.keys().filter(|x| below(x, top) && *x != top).map(|x| &x.1[top.1.len()]);
                Out::Val(match (back, from.is_empty()) {
                    (false, true) => level.min(),
                    (false, false) => level.filter(|s| *s > from).min(),
                    (true, true) => level.max(),
                    (true, false) => level.filter(|s| *s < from).max(),
                }.cloned())
            }
            Op::Query(k, back) => {
                let mut all = self.now.iter().filter(|x| x.0.0 == k.0);
                // Backwards the store stops before the unsubscripted node only if asked from there.
                let r = if *back { all.rfind(|x| x.0 < k) } else { all.find(|x| x.0 > k) };
                Out::Node(r.map(|(k, v)| (k.1.clone(), v.clone())))
            }
            Op::Name(n, back) => {
                let names = self.now.keys().map(|k| &k.0);
                Out::Val(match (back, n.is_empty()) {
                    (false, _) => names.filter(|x| *x > n).min(),
                    (true, true) => names.max(),
                    (true, false) => names.filter(|x| *x < n).max(),
                }.cloned())
            }
            Op::Start => { self.saved.push(self.now.clone()); self.level() }
            Op::Commit => { self.saved.pop(); self.level() }
            Op::Rollback(l) => {
                if (*l as usize) < self.saved.len() {
                    self.now = self.saved[*l as usize].clone();
                    self.saved.truncate(*l as usize);
                }
                self.level()
            }
        }
    }
    fn level(&self) -> Out { Out::Level(self.saved.len() as u32) }
}

const NAMES: [&[u8]; 4] = [b"A", b"AB", b"B", b"%Z"];
const SUBS: [&[u8]; 8] = [b"", b"\x01", b"1", b"12", b"2", b"a\x01", b"a", b"\xFF"];

/// `size` limits how many different nodes there are.
pub fn node(r: &mut Rng, size: usize) -> Node {
    let subs = (0..r.below(4)).map(|_| SUBS[1 + r.below(size)].to_vec()).collect();
    (NAMES[r.below(1 + size / 2)].to_vec(), subs)
}
/// Any operation but those on transactions.
pub fn random_op(r: &mut Rng, size: usize) -> Op {
    let back = r.below(2) == 1;
    match r.below(20) {
        0..=2 => Op::Get(node(r, size)),
        3..=8 => { let k = node(r, size); Op::Set(k, r.below(100).to_string().into_bytes()) }
        9 => {
            // Mostly small subtrees, or nothing would ever live long.
            let mut k = node(r, size);
            if k.1.len() < 2 && r.below(4) > 0 { k.1.extend([b"1".to_vec(), b"2".to_vec()]) }
            Op::Kill(k)
        }
        10 => Op::KillNode(node(r, size)),
        11 | 12 => Op::Data(node(r, size)),
        13 => Op::Add(node(r, size)),
        14..=16 => { let k = node(r, size); Op::Order(k, SUBS[r.below(size + 1)].to_vec(), back) }
        17 | 18 => Op::Query(node(r, size), back),
        _ => Op::Name([&b""[..], NAMES[r.below(4)]][r.below(2)].to_vec(), back),
    }
}
