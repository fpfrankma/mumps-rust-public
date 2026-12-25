//! Reads the records and makes the answer.

use crate::db::{extract, piece, truth, Db, Root};
use crate::dict::{self, Field, Place};
use crate::plan::{Key, Plan, Source};
use crate::{text, Answer, Res};
use m_store::SRes;

/// One record. Its nodes are read when the first value from them is needed, and only once.
struct Record<'a> {
    db: &'a Db<'a>,
    fields: &'a [Field],
    ien: &'a [u8],
    root: Root,
    nodes: Vec<(&'a [u8], Vec<u8>)>,
}

impl<'a> Record<'a> {
    fn node(&mut self, n: &'a [u8]) -> SRes<&[u8]> {
        let i = match self.nodes.iter().position(|x| x.0 == n) {
            Some(i) => i,
            None => { self.nodes.push((n, self.db.get(&self.root.at(&[n]))?)); self.nodes.len() - 1 }
        };
        Ok(&self.nodes[i].1)
    }
    fn stored(&mut self, i: usize) -> SRes<Vec<u8>> {
        let fields = self.fields;
        Ok(match &fields[i].place {
            Ok(Place::Ien) => self.ien.to_vec(),
            Ok(Place::Piece(n, p)) => piece(self.node(n)?, b'^', *p).to_vec(),
            Ok(Place::Chars(n, from, to)) => {
                let v = extract(self.node(n)?, *from, *to);
                // As in FileMan: only blanks are nothing.
                if v.iter().all(|c| *c == b' ') { vec![] } else { v.to_vec() }
            }
            Err(_) => vec![],
        })
    }
    fn value(&mut self, s: Source) -> Res<Vec<u8>> {
        match s {
            Source::Ien => Ok(self.ien.to_vec()),
            Source::Stored(i) => Ok(self.stored(i)?),
            Source::Text(i) => { let v = self.stored(i)?; text::readable(self.db, &self.fields[i].def, &v) }
        }
    }
}

pub fn select(db: &Db, p: &Plan) -> Res<Answer> {
    let (mut found, mut rows) = (0usize, vec![]);
    // Without an order the first rows are the answer; with one, any record can still come first.
    let enough = if p.order.is_empty() && !p.count { p.limit } else { usize::MAX };
    let mut look = |ien: &[u8], root: Root| -> Res<bool> {
        if found >= enough { return Ok(false) }
        let mut r = Record { db, fields: &p.fields, ien, root, nodes: vec![] };
        for (from, filter) in &p.filters {
            if !filter.holds(&Key::new(&r.value(*from)?, from.counts(&p.fields))) { return Ok(true) }
        }
        found += 1;
        if p.count { return Ok(true) }
        let keys = p.order.iter().map(|(s, _)| Ok(Key::new(&r.value(*s)?, s.counts(&p.fields)))).collect::<Res<Vec<_>>>()?;
        rows.push((keys, p.columns.iter().map(|c| r.value(c.1)).collect::<Res<Vec<_>>>()?));
        Ok(true)
    };
    match &p.only {
        Some(n) => {
            let root = p.table.root.at(&[n]);
            if truth(n) && n[0] != b'-' && db.exists(&root)? { look(n, root)?; }
        }
        None => db.numbers(&p.table.root, look)?,
    }
    if p.count {
        let rows = if p.limit > 0 { vec![vec![found.to_string().into_bytes()]] } else { vec![] };
        return Ok(Answer { columns: vec!["count".into()], rows });
    }
    // Equal rows stay in the order of their records.
    rows.sort_by(|a, b| {
        let one = |((x, y), (_, back)): ((&Key, &Key), &(Source, bool))| if *back { y.cmp(x) } else { x.cmp(y) };
        a.0.iter().zip(&b.0).zip(&p.order).map(one).find(|c| c.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
    });
    rows.truncate(p.limit);
    Ok(Answer { columns: p.columns.iter().map(|c| c.0.clone()).collect(), rows: rows.into_iter().map(|r| r.1).collect() })
}

pub fn tables(db: &Db) -> Res<Answer> {
    let (all, left) = dict::tables(db)?;
    let mut rows: Vec<_> = all.into_iter().map(|t| vec![t.name.into_bytes(), t.file, t.title, vec![]]).collect();
    rows.sort();
    rows.extend(left.into_iter().map(|l| vec![vec![], l.file, l.title, l.why.into()]));
    Ok(Answer { columns: ["table", "file", "title", "cannot_be_read"].map(String::from).to_vec(), rows })
}

pub fn columns(db: &Db, name: &str) -> Res<Answer> {
    let t = dict::table(db, name)?;
    let row = |name: &str, number: &[u8], kind: &str, why: &str| vec![name.into(), number.to_vec(), kind.into(), why.into()];
    let mut rows = vec![row("ien", b"", "number", "")];
    for f in dict::fields(db, &t)? {
        match f.place { Ok(_) => rows.push(row(&f.name, &f.number, f.kind.word(), "")), Err(why) => rows.push(row(&f.name, &f.number, "", why)) }
        let Some(n) = &f.text else { continue };
        let why = match text::check(db, &f.def) { Ok(()) => "", Err(crate::Stop::Query(_)) => "only M code can make it readable", Err(e) => return Err(e) };
        rows.push(row(n, &f.number, "readable text", why));
    }
    Ok(Answer { columns: ["column", "field", "type", "cannot_be_read"].map(String::from).to_vec(), rows })
}
