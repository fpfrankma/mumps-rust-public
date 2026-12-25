//! The smallest program around the interpreter, for its own tests: `mrun [--etrap TEXT] [-run ENTRY]`, routines from the
//! current folder, an empty database in memory. Without `-run`: direct mode. The real program is the `m-cli` crate.

use m_run::dev::{Devices, Ends};
use m_run::{Engine, Session};
use std::sync::Arc;

fn main() {
    let mut ses = Session::own(vec![".".into()], Ends::own(None));
    let mut entry = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--etrap" => ses.etrap = args.next().unwrap_or_default().into_bytes(),
            "-run" => entry = args.next(),
            _ => panic!("unknown option {a}"),
        }
    }
    if let Some(e) = &entry { ses.how = format!("-run {e}").into_bytes() }
    let eng = Arc::new(Engine::new(Arc::new(m_store::MemStore::new())));
    let job = eng.spawn(eng.new_job_id(), Arc::new(ses), |s| Ok(Devices::new(s)), move |job| match entry {
        Some(e) => job.run(e.as_bytes()),
        None => { let r = job.direct(); job.finish(r) }
    });
    let code = job.expect("a thread").join().ok().flatten().unwrap_or(70);
    std::process::exit(code)
}
