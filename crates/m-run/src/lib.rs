//! The interpreter. See DESIGN.md.
//!
//! ```ignore
//! let eng = Arc::new(Engine::new(store));
//! let ses = Arc::new(Session::own(vec!["routines".into()], Ends::own(None)));
//! let code = eng.spawn(eng.new_job_id(), ses, |s| Ok(Devices::new(s)), |job| job.run(b"START^PROG"))?.join();
//! ```
//! `Job::run` is `-run`, `Job::direct` is direct mode, `Job::execute` runs one line. A job lives in the thread `spawn` makes.

mod builtin;
mod cmd;
mod code;
mod codes;
pub mod dev;
mod direct;
pub mod engine;
mod eval;
mod func;
pub mod job;
mod lower;
mod order;
mod refs;
mod report;
mod session;
mod ssvn;
pub mod stop;
pub mod svn;
mod time;
mod tran;
mod trap;
mod vars;
mod zcmd;
mod zfunc;

pub use engine::{Engine, ZVERSION};
pub use job::Job;
pub use report::{problems, read, Found, Read};
pub use session::{Env, Session};
