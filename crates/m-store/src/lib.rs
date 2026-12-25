//! Globals, locks and transactions, shared by every job of the process.
//!
//! Names are plain bytes without the caret. A key is `m_value::subs::encode` of the subscripts; its byte order is M's
//! order. All methods take `&self` and may be called from any thread. `job` is the caller's $JOB.
//!
//! **Restart.** Any call inside a transaction may return `StoreErr::Restart`. The transaction is gone from then on:
//! `t_level` is 0, its changes are dropped, and every further data call by this job returns `Restart` again, so nothing
//! can slip out of the transaction by accident. Unwind to the outermost TSTART and call `t_start`; a `t_rollback(job, 0)`
//! before it does no harm. The store counts the tries itself, and after three lost ones holds other writers off.

mod ahead;
pub mod disk;
pub mod engine;
pub mod lock;
pub mod log;
pub mod mem;
pub mod overlay;
pub mod range;

pub use disk::{DiskStore, Options};
pub use lock::{LockName, Locks};
pub use mem::MemStore;

pub type Bytes = Vec<u8>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreErr {
    /// This transaction lost a conflict. The interpreter must unwind to TSTART and run it again.
    Restart,
    Io(String),
}
pub type SRes<T> = Result<T, StoreErr>;

pub trait Store: Send + Sync {
    fn get(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<Option<Bytes>>;
    fn set(&self, job: u32, name: &[u8], key: &[u8], val: &[u8]) -> SRes<()>;
    /// The node and everything below it. An empty key is the whole global.
    fn kill(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<()>;
    /// The node only.
    fn kill_node(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<()>;
    /// $DATA: 0, 1, 10 or 11.
    fn data(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<u8>;
    /// $ORDER: `parent` is the key of the level above, `last` the encoded subscript to move from (empty: from the start
    /// or the end). Returns the next encoded subscript at that level.
    fn order(&self, job: u32, name: &[u8], parent: &[u8], last: &[u8], back: bool) -> SRes<Option<Bytes>>;
    /// $QUERY: next node with a value after `key` in full order.
    fn query(&self, job: u32, name: &[u8], key: &[u8], back: bool) -> SRes<Option<(Bytes, Bytes)>>;
    /// $ORDER over global names. An empty name starts at either end.
    fn order_name(&self, job: u32, name: &[u8], back: bool) -> SRes<Option<Bytes>>;
    /// Atomic add for $INCREMENT. `add` gets the old value and returns the new one. It must not call the store.
    fn update(&self, job: u32, name: &[u8], key: &[u8], add: &mut dyn FnMut(Option<&[u8]>) -> Bytes) -> SRes<Bytes>;

    /// Nested levels count up. Only the outermost commit makes changes visible to other jobs, all at once and durably.
    fn t_start(&self, job: u32) -> SRes<()>;
    fn t_commit(&self, job: u32) -> SRes<()>;
    /// Back to this level; 0 undoes everything.
    fn t_rollback(&self, job: u32, to_level: u32) -> SRes<()>;
    fn t_level(&self, job: u32) -> u32;
    /// The M command TRESTART: drops the transaction and counts it as a lost try, so that a program that restarts itself
    /// also gets to run with others held off. Follow it with `t_start`, as after `Restart`.
    fn t_restart(&self, job: u32) -> SRes<()> { self.t_rollback(job, 0) }
    /// The job ended: roll back and forget it.
    fn end_job(&self, job: u32);
}
