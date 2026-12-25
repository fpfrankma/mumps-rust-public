//! FileMan's dictionary: which files there are, where their records lie, and what each field is.
//!
//! `^DIC(file,0)` begins with a file's name and `^DIC(file,0,"GL")` is the open reference of its records. `^DD(file,field,0)` has
//! the pieces name ^ type ^ codes or the global pointed to ^ place. Types are letters among others, and FileMan asks only
//! whether one is contained, so we do the same.

use crate::db::{extract, has, number, piece, truth, Db, Root};
use crate::text::Def;
use crate::{no, Res};
use m_store::SRes;
use std::collections::{HashMap, HashSet};

pub struct Table {
    pub file: Vec<u8>,
    pub title: Vec<u8>,
    pub name: String,
    pub root: Root,
}
/// A file that cannot be read as a table, and why.
pub struct Left {
    pub file: Vec<u8>,
    pub title: Vec<u8>,
    pub why: &'static str,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Text, Number, Date, Codes, Pointer, AnyPointer }
impl Kind {
    /// Do its values compare as numbers?
    pub fn counts(self) -> bool { matches!(self, Kind::Number | Kind::Date | Kind::Pointer) }
    pub fn word(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Number => "number",
            Kind::Date => "date",
            Kind::Codes => "code",
            Kind::Pointer => "pointer",
            Kind::AnyPointer => "pointer to one of several files",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// The number of the record itself.
    Ien,
    /// A piece of a node, between circumflexes.
    Piece(Vec<u8>, usize),
    /// Characters from, to of a node.
    Chars(Vec<u8>, usize, usize),
}

pub struct Field {
    pub number: Vec<u8>,
    pub name: String,
    /// The name of the column with the readable form, if that can differ from what is stored.
    pub text: Option<String>,
    pub kind: Kind,
    /// Or why there is no single stored value.
    pub place: Result<Place, &'static str>,
    pub def: Def,
}

/// Lower case, and an underscore for everything that is neither a letter nor a digit, but none at the ends or twice in a row.
fn plain(name: &[u8]) -> String {
    let mut o = String::new();
    for c in name {
        if c.is_ascii_alphanumeric() { o.push(c.to_ascii_lowercase() as char) } else if !o.is_empty() && !o.ends_with('_') { o.push('_') }
    }
    if o.ends_with('_') { o.pop(); }
    // SQL would take it for a number.
    if o.starts_with(|c: char| c.is_ascii_digit()) { o.insert(0, '_') }
    o
}

/// Makes names unique: where several are the same, or one is in `taken`, each gets its number behind it. A name that only one
/// has stays as it is, whatever the others get.
fn unique(names: &mut [(String, &[u8])], taken: &mut HashSet<String>) {
    let mut count: HashMap<String, usize> = HashMap::new();
    for (n, _) in names.iter() { *count.entry(n.clone()).or_default() += 1 }
    let clear: Vec<bool> = names.iter().map(|(n, _)| !n.is_empty() && count[n] == 1 && !taken.contains(n)).collect();
    taken.extend(names.iter().zip(&clear).filter(|x| *x.1).map(|x| x.0 .0.clone()));
    for ((n, number), _) in names.iter_mut().zip(&clear).filter(|x| !x.1) {
        loop {
            *n = format!("{n}_{}", plain(number).trim_start_matches('_'));
            if taken.insert(n.clone()) { break }
        }
    }
}

fn title(head: &Option<Vec<u8>>) -> &[u8] { head.as_deref().map_or(b"", |h| piece(h, b'^', 1)) }

/// `at` is ^DIC(file), and `head` its node 0. The name is the plain one, which other files can have as well.
fn file(db: &Db, number: &[u8], at: &Root, head: &Option<Vec<u8>>) -> SRes<Result<Table, Left>> {
    let title = title(head).to_vec();
    let global = db.get(&at.at(&[b"0", b"GL"]))?;
    let why = match Root::parse(&global) {
        _ if head.is_none() => "^DIC(file,0) is missing",
        _ if global.is_empty() => "no global is named for it",
        None => "its global is not a constant reference",
        Some(_) if !db.exists(&Root::new(b"DD", &[number]))? => "it has no fields in ^DD",
        Some(root) => return Ok(Ok(Table { file: number.to_vec(), name: plain(&title), title, root })),
    };
    Ok(Err(Left { file: number.to_vec(), title, why }))
}

/// All files whose title `wanted` accepts, with their plain names.
fn files(db: &Db, wanted: impl Fn(&[u8]) -> bool) -> Res<(Vec<Table>, Vec<Left>)> {
    let (mut all, mut left) = (vec![], vec![]);
    db.numbers(&Root::new(b"DIC", &[]), |number, at| -> Res<bool> {
        let head = db.value(&at.at(&[b"0"]))?;
        if wanted(title(&head)) {
            match file(db, number, &at, &head)? { Ok(t) => all.push(t), Err(l) => left.push(l) }
        }
        Ok(true)
    })?;
    Ok((all, left))
}

pub fn tables(db: &Db) -> Res<(Vec<Table>, Vec<Left>)> {
    let (mut all, left) = files(db, |_| true)?;
    let mut names: Vec<_> = all.iter().map(|t| (t.name.clone(), &t.file[..])).collect();
    unique(&mut names, &mut HashSet::new());
    let names: Vec<String> = names.into_iter().map(|n| n.0).collect();
    for (t, n) in all.iter_mut().zip(names) { t.name = n }
    Ok((all, left))
}

pub fn table(db: &Db, name: &str) -> Res<Table> {
    let (mut same, left) = files(db, |t| plain(t) == name)?;
    if same.len() == 1 && !name.is_empty() { return Ok(same.remove(0)) }
    // It can be one of the longer names that files get when several have the same title.
    let mut all = tables(db)?.0;
    if let Some(i) = all.iter().position(|t| t.name == name) { return Ok(all.swap_remove(i)) }
    let same: Vec<&str> = all.iter().filter(|t| plain(&t.title) == name).map(|t| &t.name[..]).collect();
    if !same.is_empty() { return no(format!("several files are called {name}; choose {}", same.join(" or "))) }
    if let Some(l) = left.first() { return no(format!("{name}, file {}, cannot be read: {}", String::from_utf8_lossy(&l.file), l.why)) }
    no(format!("there is no table {name}; SHOW TABLES lists them"))
}

pub fn fields(db: &Db, t: &Table) -> Res<Vec<Field>> {
    let mut all = vec![];
    db.numbers(&Root::new(b"DD", &[&t.file]), |number, at| -> Res<bool> {
        let Some(node) = db.value(&at.at(&[b"0"]))? else { return Ok(true) };
        all.push(field(db, t, number, &at, node)?);
        Ok(true)
    })?;
    let mut taken = HashSet::from(["ien".to_string()]);
    let mut names: Vec<_> = all.iter().map(|f: &Field| (f.name.clone(), &f.number[..])).collect();
    unique(&mut names, &mut taken);
    let names: Vec<String> = names.into_iter().map(|n| n.0).collect();
    let mut texts: Vec<_> = all.iter().zip(&names).filter(|(f, _)| f.text.is_some()).map(|(f, n)| (format!("{n}_text"), &f.number[..])).collect();
    unique(&mut texts, &mut taken);
    let mut texts = texts.into_iter().map(|n| n.0).collect::<Vec<_>>().into_iter();
    for (f, n) in all.iter_mut().zip(names) {
        f.name = n;
        if f.text.is_some() { f.text = texts.next() }
    }
    Ok(all)
}

fn field(db: &Db, t: &Table, number_: &[u8], at: &Root, node: Vec<u8>) -> Res<Field> {
    let ty = piece(&node, b'^', 2);
    let kind = match ty {
        _ if has(ty, b'P') => Kind::Pointer,
        _ if has(ty, b'V') => Kind::AnyPointer,
        _ if has(ty, b'S') => Kind::Codes,
        _ if has(ty, b'D') => Kind::Date,
        _ if has(ty, b'N') => Kind::Number,
        _ => Kind::Text,
    };
    let place = if truth(ty) {
        let inner = db.get(&Root::new(b"DD", &[&crate::db::number_text(ty), b".01", b"0"]))?;
        Err(if has(piece(&inner, b'^', 2), b'W') { "it is a text of several lines" } else { "it is a table inside each record" })
    } else if has(ty, b'C') {
        Err("it is computed by M code")
    } else if number_ == b".001" {
        Ok(Place::Ien)
    } else {
        place(piece(&node, b'^', 4))
    };
    let name = plain(piece(&node, b'^', 1));
    let def = Def::new(db, &t.file, number_, at, node)?;
    let text = (place.is_ok() && def.differs()).then(String::new);
    Ok(Field { number: number_.to_vec(), name, text, kind, place, def })
}

/// `node;piece` or `node;Efrom,to`.
fn place(p: &[u8]) -> Result<Place, &'static str> {
    let (node, what) = (piece(p, b';', 1), piece(p, b';', 2));
    let whole = |t: &[u8]| number(t).as_i64().and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
    if node.is_empty() { return Err("the dictionary does not say where it is stored") }
    if what.first() == Some(&b'E') {
        let (from, to) = (whole(extract(piece(what, b',', 1), 2, 99)), whole(piece(what, b',', 2)));
        if from > 0 && to > 0 { return Ok(Place::Chars(node.to_vec(), from, to)) }
    } else if whole(what) > 0 {
        return Ok(Place::Piece(node.to_vec(), whole(what)));
    }
    Err("the dictionary does not say where it is stored")
}
