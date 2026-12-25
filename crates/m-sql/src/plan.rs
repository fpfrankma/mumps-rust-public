//! A query whose names have been found in the dictionary: what to take from each record, and which records to look at.

use crate::db::{number, Db};
use crate::dict::{fields, table, Field, Kind, Table};
use crate::parse::{is_number, Literal, Op, Select, Test, What};
use crate::{no, text, Res};
use m_value::Num;
use std::cmp::Ordering;

pub struct Plan {
    pub table: Table,
    pub fields: Vec<Field>,
    pub columns: Vec<(String, Source)>,
    pub count: bool,
    pub filters: Vec<(Source, Filter)>,
    pub order: Vec<(Source, bool)>,
    pub limit: usize,
    /// The only record that can match, if the query says which.
    pub only: Option<Vec<u8>>,
}

/// Where a column comes from: the number of the record, or a field as it is stored or in its readable form.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source { Ien, Stored(usize), Text(usize) }

pub enum Filter { Null(bool), Compare(Op, Key) }

/// A value for comparing. In columns that hold numbers, numbers come first and by value; what is no number is still
/// data and comes after them.
#[derive(PartialEq, Debug)]
pub enum Key { Num(Num), Text(Vec<u8>), Null }

impl Key {
    pub fn new(v: &[u8], counts: bool) -> Key {
        match v {
            b"" => Key::Null,
            v if counts && is_number(v) => Key::Num(number(v)),
            v => Key::Text(v.to_vec()),
        }
    }
    pub fn cmp(&self, o: &Key) -> Ordering {
        let class = |k: &Key| match k { Key::Num(_) => 0, Key::Text(_) => 1, Key::Null => 2 };
        match (self, o) {
            (Key::Num(a), Key::Num(b)) => a.cmp(*b),
            (Key::Text(a), Key::Text(b)) => a.cmp(b),
            _ => class(self).cmp(&class(o)),
        }
    }
}

impl Filter {
    /// Comparing with NULL never holds, and text is neither above nor below a number.
    pub fn holds(&self, v: &Key) -> bool {
        let Filter::Compare(op, with) = self else { return matches!(self, Filter::Null(want) if (*v == Key::Null) == *want) };
        if *v == Key::Null { return false }
        if matches!(v, Key::Num(_)) != matches!(with, Key::Num(_)) { return *op == Op::Ne }
        let c = v.cmp(with);
        match op {
            Op::Eq => c.is_eq(),
            Op::Ne => c.is_ne(),
            Op::Lt => c.is_lt(),
            Op::Gt => c.is_gt(),
            Op::Le => c.is_le(),
            Op::Ge => c.is_ge(),
        }
    }
}

impl Source {
    pub fn counts(self, f: &[Field]) -> bool { match self { Source::Ien => true, Source::Stored(i) => f[i].kind.counts(), Source::Text(_) => false } }
}

pub fn plan(db: &Db, s: &Select) -> Res<Plan> {
    let table = table(db, &s.table)?;
    let f = fields(db, &table)?;
    let find = |n: &str| source(db, &table, &f, n);
    let mut columns = vec![];
    match &s.what {
        What::Count => {}
        What::Columns(c) => for n in c { columns.push((n.clone(), find(n)?)) },
        // The readable forms are not among them: for some fields there is none here, and then no `*` would work.
        What::All => {
            columns.push(("ien".into(), Source::Ien));
            columns.extend(f.iter().enumerate().filter(|(_, f)| f.place.is_ok()).map(|(i, f)| (f.name.clone(), Source::Stored(i))));
        }
    }
    let mut filters = vec![];
    for c in &s.conditions {
        let from = find(&c.column)?;
        filters.push((from, match &c.test { Test::Null(b) => Filter::Null(*b), Test::Compare(op, l) => Filter::Compare(*op, key(&c.column, from, &f, l)?) }));
    }
    let order = s.order.iter().map(|(n, back)| Ok((find(n)?, *back))).collect::<Res<Vec<_>>>()?;
    let only = filters.iter().find_map(|f| match f {
        (Source::Ien, Filter::Compare(Op::Eq, Key::Num(n))) => Some(n.to_bytes()),
        _ => None,
    });
    Ok(Plan { columns, count: s.what == What::Count, filters, order, limit: s.limit.unwrap_or(usize::MAX), only, fields: f, table })
}

fn source(db: &Db, t: &Table, f: &[Field], name: &str) -> Res<Source> {
    if name == "ien" { return Ok(Source::Ien) }
    if let Some(i) = f.iter().position(|f| f.name == name) {
        return match f[i].place { Ok(_) => Ok(Source::Stored(i)), Err(why) => no(format!("{name} cannot be read yet: {why}")) };
    }
    if let Some(i) = f.iter().position(|f| f.text.as_deref() == Some(name)) {
        text::check(db, &f[i].def)?;
        return Ok(Source::Text(i));
    }
    let same: Vec<&str> = f.iter().map(|f| &f.name[..]).filter(|n| n.strip_prefix(name).is_some_and(|r| r.starts_with('_') && r[1..].bytes().all(|c| c.is_ascii_digit() || c == b'_'))).collect();
    if same.len() > 1 { return no(format!("{} has no single column {name}; choose {}", t.name, same.join(" or "))) }
    no(format!("{} has no column {name}; SHOW COLUMNS FROM {} lists them", t.name, t.name))
}

/// The value to compare a column with. A mistake about its type is an error, because otherwise it would silently find nothing.
fn key(name: &str, from: Source, f: &[Field], l: &Literal) -> Res<Key> {
    let kind = match from { Source::Ien => Kind::Number, Source::Stored(i) => f[i].kind, Source::Text(_) => Kind::Text };
    match l {
        Literal::Text(t) if t.is_empty() => no(format!("an empty {name} is NULL; write IS NULL or IS NOT NULL")),
        Literal::Number(n) if kind.counts() => Ok(Key::Num(number(n.as_bytes()))),
        Literal::Text(t) if kind.counts() && is_number(t) => Ok(Key::Num(number(t))),
        Literal::Text(t) if kind.counts() => no(format!("{name} is a {}, and '{}' is no number", kind.word(), String::from_utf8_lossy(t))),
        Literal::Text(t) => Ok(Key::Text(t.clone())),
        Literal::Number(n) => no(format!("{name} is text; write '{n}'")),
    }
}
