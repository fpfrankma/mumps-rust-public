//! Several programs `m` on one database. The first one opens it and is the host; each further one connects to the host, which
//! runs its job as a thread of its own, and only lends it its terminal, folder and environment. So all jobs share globals,
//! locks and transactions as those begun with JOB always have.
//!
//! In the database's folder, `m.lock` is locked for as long as somebody has the database open or is about to, and `m.server`
//! says how to reach the host. The system gives the lock back however a process ends, so whoever gets it knows that an
//! `m.server` he finds is old.

pub mod client;
pub mod host;
mod secret;
mod wire;

pub use wire::{Start, Want};

use std::fs::{File, OpenOptions, TryLockError};
use std::net::TcpStream;
use std::path::Path;
use std::time::{Duration, Instant};

/// How long to try to open the database or to reach its host. Opening one after a crash and closing one with much to write take
/// seconds; nobody can be reached then.
const PATIENCE: Duration = Duration::from_secs(30);

/// Held by the host.
pub struct Lock(#[allow(dead_code)] File);

fn take(dir: &Path) -> std::io::Result<Option<Lock>> {
    let f = OpenOptions::new().create(true).truncate(false).write(true).open(dir.join("m.lock"))?;
    match f.try_lock() {
        Ok(()) => { let _ = std::fs::remove_file(secret::path(dir)); Ok(Some(Lock(f))) }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub enum Way {
    /// Nobody has the database open: open it.
    Host(Lock),
    /// Somebody has, and this is the line to him.
    Guest(TcpStream),
}

/// Programs start and end at any moment, so what is true now may not be in a millisecond: tries both until one works.
pub fn find(dir: &Path, want: Want) -> Result<Way, String> {
    let trouble = |e: &dyn std::fmt::Display| format!("database {}: {e}", dir.display());
    let end = Instant::now() + PATIENCE;
    for n in 0u32.. {
        if let Some(l) = take(dir).map_err(|e| trouble(&e))? { return Ok(Way::Host(l)) }
        let why = match client::call(dir, want) {
            Ok(s) => return Ok(Way::Guest(s)),
            Err(client::No::Refused(why)) => return Err(trouble(&why)),
            Err(client::No::Nobody(why)) => why,
        };
        if Instant::now() > end { return Err(trouble(&format!("another program has it open, but cannot be reached ({why})"))) }
        // Not all at the same moment.
        std::thread::sleep(Duration::from_millis(5 + (std::process::id().wrapping_add(n * 7) % 20) as u64));
    }
    unreachable!("the loop ends by returning")
}
