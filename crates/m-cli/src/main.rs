//! The program `m`: runs a routine or gives a prompt.

mod check;
mod load;
mod program;
mod share;

use m_run::dev::{std_file, Devices, Ends};
use m_run::engine::lock;
use m_run::{Engine, Env};
use m_store::{DiskStore, MemStore, Store};
use program::{answer, work, Program};
use share::client::{run, until_the_end};
use share::host::Host;
use share::{find, Start, Want, Way};
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const HELP: &str = "\
m [options] [-direct]              a prompt (YDB> or what M_PROMPT says)
m [options] -run LABEL^ROUTINE ... runs a routine; the rest is in $ZCMDLINE
m --db FOLDER --server             only keeps the database open for others, until --stop
m --db FOLDER --stop               ends the program that has the database open, server or not
m --check FILE|FOLDER ...          says what is wrong in routines without running them; exit code 1 if anything is
m --check --leaks FILE|FOLDER ...  the same, and names variables that a routine changes for its callers without NEW

m --db FOLDER --sql QUERY          answers a query about the files of VA FileMan, with tabs between the columns; it only reads.
                                   SHOW TABLES and SHOW COLUMNS FROM a table say what there is

  --routines DIR[;DIR]   folders with routines (default: the current folder)
  --db FOLDER            the database; without it globals live in memory only
  --load-gsa FILE        loads globals: two header lines, then references and values on alternating lines
  --load-zwr FILE        loads globals in ZWRITE format
  --tty-pipe             treat standard input and output as a terminal, although they are pipes
  --tty-size ROWS,COLS   the same with another size than 66,300
  --mvts                 --tty-pipe, prompt @>, 300 columns and 66 rows, database in the current folder, which
                         the --load options fill once

Several programs can use one database. The first has it open and runs the jobs of the others as well, so when it is killed they end
with an error; when its own work is done, it waits for them and for jobs begun with JOB. With a server no program depends on another
one. --load works only while no other program is there.

--stop ends all jobs on the database, those of connected programs and those begun with JOB as well: open transactions are rolled back,
the programs end with code 241. It returns when the database is closed.

With M_MESSAGES=1 in the environment the compiler's messages appear for every routine with lines that do not compile. Otherwise
only for files that are changed while m runs, and by ZCOMPILE.
";

#[derive(Default)]
struct Args {
    run: Option<Vec<u8>>,
    cmdline: Vec<u8>,
    routines: Vec<PathBuf>,
    db: Option<PathBuf>,
    load: Vec<(fn(&dyn Store, u32, &Path) -> std::io::Result<u64>, PathBuf)>,
    /// Rows and columns of the terminal to pretend.
    size: Option<(i64, i64)>,
    mvts: bool,
    server: bool,
    stop: bool,
    sql: Option<String>,
    check: Vec<PathBuf>,
    leaks: bool,
}

fn parse(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut a = Args::default();
    while let Some(w) = it.next() {
        let mut value = || it.next().ok_or(format!("{w} needs a value"));
        match w.as_str() {
            "-direct" => {}
            "-run" | "-r" => {
                a.run = Some(value()?.into_bytes());
                a.cmdline = it.by_ref().collect::<Vec<_>>().join(" ").into_bytes();
            }
            "--routines" => a.routines.extend(value()?.split(';').filter(|d| !d.is_empty()).map(PathBuf::from)),
            "--db" => a.db = Some(value()?.into()),
            "--server" => a.server = true,
            "--stop" => a.stop = true,
            "--sql" => a.sql = Some(value()?),
            "--check" => {
                let mut rest: Vec<String> = it.by_ref().collect();
                let all = rest.len();
                rest.retain(|w| w != "--leaks");
                a.leaks = rest.len() < all;
                if rest.is_empty() { return Err("--check needs a file or folder".into()) }
                a.check = rest.into_iter().map(PathBuf::from).collect();
            }
            "--load-gsa" => a.load.push((load::gsa, value()?.into())),
            "--load-zwr" => a.load.push((load::zwr, value()?.into())),
            "--tty-pipe" => { a.size.get_or_insert((66, 300)); }
            "--tty-size" => a.size = Some(size(&value()?).ok_or("--tty-size needs ROWS,COLUMNS")?),
            "--mvts" => { a.size.get_or_insert((66, 300)); a.mvts = true }
            "--help" | "-h" => return Err(HELP.into()),
            _ => return Err(format!("unknown option {w}\n\n{HELP}")),
        }
    }
    if a.routines.is_empty() { a.routines.push(".".into()) }
    if a.mvts && a.db.is_none() { a.db = Some("mumps.db".into()) }
    if (a.server || a.stop) && a.db.is_none() { return Err("--server and --stop need --db".into()) }
    if (a.server || a.stop) && (a.run.is_some() || a.sql.is_some()) { return Err("--server and --stop do not run anything".into()) }
    if a.sql.is_some() && a.run.is_some() { return Err("--sql and -run do not go together".into()) }
    Ok(a)
}

fn size(v: &str) -> Option<(i64, i64)> {
    let (r, c) = v.split_once(',')?;
    Some((r.parse().ok()?, c.parse().ok()?))
}

/// What there is to load. In --mvts the same command is started again and again in one folder: what tests have SET must stay as
/// it is.
fn to_load<'a>(a: &'a Args, db: Option<&Path>) -> &'a [(fn(&dyn Store, u32, &Path) -> std::io::Result<u64>, PathBuf)] {
    if a.mvts && db.is_some_and(|d| d.join("loaded").exists()) { &[] } else { &a.load }
}
fn load(a: &Args, db: Option<&Path>, store: &dyn Store) -> Result<(), String> {
    let all = to_load(a, db);
    for (f, p) in all { f(store, 1, p).map_err(|e| e.to_string())?; }
    if let Some(d) = db.filter(|_| a.mvts && !all.is_empty()).map(|d| d.join("loaded")) { std::fs::write(&d, b"").map_err(|e| format!("{}: {e}", d.display()))? }
    Ok(())
}

fn program(a: &Args) -> Program {
    let ends = Ends::own(a.size);
    let usual = if a.mvts { "@>" } else { "YDB>" };
    Program {
        run: a.run.clone(), sql: a.sql.clone(), cmdline: a.cmdline.clone(), prompt: std::env::var("M_PROMPT").unwrap_or(usual.into()).into_bytes(),
        dirs: a.routines.clone(), dir: std::env::current_dir().unwrap_or_default(), messages: std::env::var_os("M_MESSAGES").is_some(),
        tty: ends.tty.filter(|_| a.sql.is_none()), on_disk: ends.on_disk,
    }
}

fn start(mut a: Args) -> Result<i32, String> {
    if !a.check.is_empty() { return check::check(std::mem::take(&mut a.check), a.leaks) }
    let Some(db) = a.db.clone() else {
        let store = Arc::new(MemStore::new());
        load(&a, None, &*store)?;
        return alone(&a, Arc::new(Engine::new(store)), None);
    };
    if a.stop { return stop(&db) }
    std::fs::create_dir_all(&db).map_err(|e| format!("database {}: {e}", db.display()))?;
    let _lock = match find(&db, Want::Run)? {
        Way::Host(l) => l,
        Way::Guest(_) if a.server => return Err(format!("database {}: another program has it open already", db.display())),
        Way::Guest(_) if !to_load(&a, Some(&db)).is_empty() => {
            return Err(format!("database {}: another program has it open, and --load works only without others", db.display()))
        }
        Way::Guest(s) => return run(s, &Start { process: std::process::id(), env: std::env::vars_os().collect(), program: program(&a) }),
    };
    let store: Arc<dyn Store> = Arc::new(DiskStore::open(&db).map_err(|e| format!("database {}: {e:?}", db.display()))?);
    load(&a, Some(&db), &*store)?;
    let code = host(&a, &db, Arc::new(Engine::new(store.clone())));
    close(store);
    code
}

/// Runs what the program is for, and then waits for others.
fn host(a: &Args, db: &Path, eng: Arc<Engine>) -> Result<i32, String> {
    let host = match Host::open(eng.clone(), db, !a.server) {
        Ok(h) => Some(h),
        Err(e) if a.server => return Err(format!("database {}: nobody could connect to this server: {e}", db.display())),
        // It has the database, and that is what it was started for.
        Err(_) => None,
    };
    if !a.server { return alone(a, eng, host) }
    eprintln!("m: database {} is open for others until --stop", db.display());
    if let Some(h) = host { h.wait(true) }
    Ok(0)
}

fn alone(a: &Args, eng: Arc<Engine>, host: Option<Arc<Host>>) -> Result<i32, String> {
    let program = program(a);
    let console = program.tty.as_ref().is_some_and(|t| t.real);
    let code = match &program.sql {
        Some(q) => answer(&*eng.store, eng.new_job_id(), q, &mut *ManuallyDrop::new(std_file(1)), &mut std::io::stderr()),
        None => {
            let ses = Arc::new(program.session(Env::default(), None));
            let run = program.run;
            let job = eng.spawn(eng.new_job_id(), ses, |s| Ok(Devices::new(s)), move |job| work(job, run));
            job.map_err(|e| String::from_utf8_lossy(&e.text()).into_owned())?.join().ok().flatten().unwrap_or(1)
        }
    };
    match host {
        Some(h) => {
            if console && h.has_guests() { eprintln!("m: other programs still use this database; this one ends when they do") }
            h.wait(false)
        }
        // Jobs started with JOB are threads of this process: it lives until they are done, as their processes would.
        None => while !lock(&eng.jobs).is_empty() { std::thread::sleep(Duration::from_millis(20)) },
    }
    Ok(code)
}

/// The store writes everything into its file when the last job lets go of it, so that the next start is fast. If one does not,
/// nothing is lost: it is all in the log.
fn close(store: Arc<dyn Store>) {
    let end = Instant::now() + Duration::from_secs(2);
    while Arc::strong_count(&store) > 1 && Instant::now() < end { std::thread::sleep(Duration::from_millis(1)) }
}

fn stop(db: &Path) -> Result<i32, String> {
    if !db.join("base.redb").exists() { return Err(format!("database {}: there is none", db.display())) }
    match find(db, Want::Stop)? {
        Way::Host(_) => Err(format!("database {}: no program has it open", db.display())),
        Way::Guest(s) => { until_the_end(s); Ok(0) }
    }
}

fn main() {
    let args = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned());
    let code = parse(args).and_then(start).unwrap_or_else(|e| { eprintln!("{e}"); 2 });
    // The system keeps eight bits; YottaDB does not let a failure look like success.
    std::process::exit(if code != 0 && code & 255 == 0 { 255 } else { code });
}
