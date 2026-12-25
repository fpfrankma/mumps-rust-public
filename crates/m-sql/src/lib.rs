//! Read-only SQL over files that VA FileMan keeps. Nobody describes the tables: FileMan's own dictionary says which files and
//! fields there are and where each value lies, and that is read anew for every query.
//!
//! `dict` reads the dictionary, `parse` the query, `plan` puts both together, `run` reads the records, and `text` makes stored
//! values readable by FileMan's rules. Everything goes through `trait Store`, and only through its reading calls.

mod db;
mod dict;
mod parse;
mod plan;
mod run;
mod text;

use m_store::{Store, StoreErr};

/// NULL is the empty string, as in FileMan, which does not know the difference.
#[derive(Debug, Default, PartialEq)]
pub struct Answer {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Vec<u8>>>,
}

pub enum Stop {
    /// The query is wrong or asks for something that is not there; the text says what.
    Query(String),
    Store(StoreErr),
}
impl From<StoreErr> for Stop {
    fn from(e: StoreErr) -> Stop { Stop::Store(e) }
}
pub type Res<T> = Result<T, Stop>;
fn no<T>(why: impl Into<String>) -> Res<T> { Err(Stop::Query(why.into())) }

/// Answers one query for a job that has no transaction open. It sees the database as it was at one moment.
pub fn query(store: &dyn Store, job: u32, sql: &str) -> Result<Answer, String> {
    let ask = parse::parse(sql)?;
    loop {
        let r = once(store, job, &ask);
        if r.is_err() { let _ = store.t_rollback(job, 0); }
        match r {
            Ok(a) => return Ok(a),
            // Somebody changed what this query had read. After a few tries the store holds the others off.
            Err(Stop::Store(StoreErr::Restart)) => {}
            Err(Stop::Store(StoreErr::Io(e))) => return Err(format!("the database cannot be read: {e}")),
            Err(Stop::Query(e)) => return Err(e),
        }
    }
}

fn once(store: &dyn Store, job: u32, ask: &parse::Ask) -> Res<Answer> {
    store.t_start(job)?;
    let db = db::Db::new(store, job);
    let a = match ask {
        parse::Ask::Tables => run::tables(&db)?,
        parse::Ask::Columns(t) => run::columns(&db, t)?,
        parse::Ask::Select(s) => run::select(&db, &plan::plan(&db, s)?)?,
    };
    store.t_commit(job)?;
    Ok(a)
}

/// A header and one line per row, with tabs between the values. As in PostgreSQL's COPY, `\t`, `\n`, `\r` and `\\` stand for
/// those characters inside a value, so that every line has the same number of tabs.
pub fn tabs(a: &Answer) -> Vec<u8> {
    let mut o = a.columns.join("\t").into_bytes();
    o.push(b'\n');
    for r in &a.rows {
        for (i, v) in r.iter().enumerate() {
            if i > 0 { o.push(b'\t') }
            for b in v {
                match b {
                    b'\t' => o.extend(b"\\t"),
                    b'\n' => o.extend(b"\\n"),
                    b'\r' => o.extend(b"\\r"),
                    b'\\' => o.extend(b"\\\\"),
                    b => o.push(*b),
                }
            }
        }
        o.push(b'\n');
    }
    o
}
