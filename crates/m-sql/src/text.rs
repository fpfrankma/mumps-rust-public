//! The readable form of stored values, by the rules of FileMan's $$EXTERNAL^DIDU, whose flag "A" makes bad data empty and not an
//! error: codes become their meaning, dates words, and a pointer the readable name of the record it leads to, through as many
//! files as it takes. A field can also have M code for this; that cannot be done here, and the query is refused.

use crate::db::{extract, has, number, number_text, piece, truth, Db, Root};
use crate::{no, Res};
use m_store::SRes;
use m_value::Num;
use std::collections::HashSet;
use std::rc::Rc;

/// What the rules need to know about a field.
#[derive(Clone, Debug)]
pub struct Def {
    file: Vec<u8>,
    field: Vec<u8>,
    ty: Vec<u8>,
    /// Codes, or the global that a pointer leads to.
    more: Vec<u8>,
    /// M code makes it readable.
    code: bool,
}

/// The file DESTINATION has a rule of its own: its values stay as they are.
const DESTINATION: &[u8] = b".2";

impl Def {
    pub fn new(db: &Db, file: &[u8], field: &[u8], at: &Root, node: Vec<u8>) -> SRes<Def> {
        let ty = piece(&node, b'^', 2).to_vec();
        // `t` stands for types that sites define; their code lies elsewhere.
        let code = has(&ty, b't') || has(&ty, b'O') && !db.get(&at.at(&[b"2"]))?.is_empty();
        Ok(Def { file: file.to_vec(), field: field.to_vec(), more: piece(&node, b'^', 3).to_vec(), ty, code })
    }
    /// Can the readable form be another than the stored one?
    pub fn differs(&self) -> bool { b"OSPVDt".iter().any(|c| has(&self.ty, *c)) }

    fn next_file(&self) -> Vec<u8> {
        if self.more == b"DIC(.2," { DESTINATION.to_vec() } else { number_text(self.ty.splitn(2, |c| *c == b'P').nth(1).unwrap_or(b"")) }
    }
    fn needs_code<T>(&self) -> Res<T> {
        let t = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        no(format!("only M code can make field {} of file {} readable; its stored value can be read", t(&self.field), t(&self.file)))
    }
}

/// The first field of a file, which names its records.
fn name_of(db: &Db, file: &[u8]) -> SRes<Option<Rc<Def>>> {
    if let Some(d) = db.defs.borrow().get(file) { return Ok(d.clone()) }
    let at = Root::new(b"DD", &[file, b".01"]);
    let node = db.get(&at.at(&[b"0"]))?;
    let def = if piece(&node, b'^', 2).is_empty() { None } else { Some(Rc::new(Def::new(db, file, b".01", &at, node)?)) };
    db.defs.borrow_mut().insert(file.to_vec(), def.clone());
    Ok(def)
}

/// Refuses before anything is read, if the dictionary alone shows that M code is needed.
pub fn check(db: &Db, def: &Def) -> Res<()> {
    let (mut def, mut seen) = (Rc::new(def.clone()), HashSet::new());
    loop {
        if def.code { return if def.file == DESTINATION { Ok(()) } else { def.needs_code() } }
        if has(&def.ty, b'D') && !b"PVS".iter().any(|c| has(&def.ty, *c)) { return dates(db).map(|_| ()) }
        if !has(&def.ty, b'P') || truth(&def.ty) || !seen.insert(def.next_file()) || def.next_file() == DESTINATION { return Ok(()) }
        match name_of(db, &def.next_file())? { Some(d) => def = d, None => return Ok(()) }
    }
}

pub fn readable(db: &Db, def: &Def, value: &[u8]) -> Res<Vec<u8>> {
    if value.is_empty() { return Ok(vec![]) }
    let (mut def, mut value) = (Rc::new(def.clone()), value.to_vec());
    loop {
        if def.code { return if def.file == DESTINATION { Ok(value) } else { def.needs_code() } }
        let (any, one) = (has(&def.ty, b'V'), has(&def.ty, b'P'));
        if truth(&def.ty) || !one && !any { return end(db, &def, value) }
        let bad = |v: Vec<u8>| Ok(if def.file == DESTINATION { v } else { vec![] });
        if !truth(&value) { return bad(value) }
        // A pointer to one of several files is `record;global`, and the global's node 0 has the file's number.
        let global = if one { def.more.clone() } else { piece(&value, b';', 2).to_vec() };
        let Some(root) = (!global.is_empty()).then(|| Root::parse(&[b"^", &global[..]].concat())).flatten() else { return bad(value) };
        let next = if one { def.next_file() } else { number_text(piece(&db.get(&root.at(&[b"0"]))?, b'^', 2)) };
        if !truth(&next) { return bad(value) }
        let record = root.at(&[&number_text(&value)]);
        if !db.exists(&record)? { return bad(value) }
        value = piece(&db.get(&record.at(&[b"0"]))?, b'^', 1).to_vec();
        if next == DESTINATION || value.is_empty() { return Ok(value) }
        let Some(d) = name_of(db, &next)? else { return Ok(vec![]) };
        def = d;
    }
}

/// The readable form of a value that is no pointer.
fn end(db: &Db, def: &Def, value: Vec<u8>) -> Res<Vec<u8>> {
    if def.file == DESTINATION { return Ok(value) }
    if has(&def.ty, b'C') || has(&def.ty, b'W') || truth(&def.ty) { return Ok(vec![]) }
    if has(&def.ty, b'S') { return Ok(meaning(&def.more, &value)) }
    if has(&def.ty, b'D') && truth(&value) { return Ok(dates(db)?.write(&value)) }
    Ok(value)
}
fn dates(db: &Db) -> Res<Dates> {
    if db.dates.get().is_none() { let _ = db.dates.set(Dates::read(db)?); }
    match db.dates.get() {
        Some(Some(d)) => Ok(*d),
        _ => no("this database writes dates in a way of its own, by M code in ^DD(\"DD\"); their stored values can be read"),
    }
}

/// `M:MALE;F:FEMALE`
fn meaning(codes: &[u8], value: &[u8]) -> Vec<u8> {
    let (codes, value) = ([b";", codes].concat(), [b";", value, b":"].concat());
    let at = codes.windows(value.len()).position(|w| w == value);
    at.map_or(vec![], |i| piece(&codes[i + value.len()..], b';', 1).to_vec())
}

/// How a database writes dates: ^DD("DD") holds M code for it. We know the usual call and two of its formats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dates { short: bool, upper: bool }

impl Dates {
    pub fn read(db: &Db) -> SRes<Option<Dates>> {
        let code = db.get(&Root::new(b"DD", &[b"DD"]))?;
        let format = code.strip_prefix(b"S Y=$$FMTE^DILIBF(Y,\"").and_then(|c| c.strip_suffix(b"\")"));
        Ok(match format {
            Some(b"1") => Some(Dates { short: false, upper: false }),
            Some(b"1U") => Some(Dates { short: false, upper: true }),
            Some(b"5") => Some(Dates { short: true, upper: false }),
            Some(b"5U") => Some(Dates { short: true, upper: true }),
            _ => None,
        })
    }

    /// `2650402.0830` is APR 02, 1965@08:30 or, in the short format, APR 2,1965@08:30: three digits for the year since 1700, two
    /// each for month and day, and the time as a fraction. Month and day can be 0, for dates that are not known better.
    pub fn write(self, v: &[u8]) -> Vec<u8> {
        const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        let (month, day) = (extract(v, 4, 5), extract(v, 6, 7));
        let mut o = vec![];
        if truth(month) {
            let m = MONTHS.get((number(month).trunc_i64() - 1).max(0) as usize).unwrap_or(&"").as_bytes();
            o.extend(if self.upper { m.to_ascii_uppercase() } else { m.to_vec() });
            o.push(b' ');
        }
        if truth(day) { o.extend(if self.short { [&number_text(day), &b","[..]].concat() } else { [day, b", "].concat() }) }
        o.extend(number(extract(v, 1, 3)).add(Num::from_i64(1700)).unwrap_or(Num::from_i64(1700)).to_bytes());
        let time = [b".", extract(&[piece(v, b'.', 2), b"000000"].concat(), 1, 7)].concat();
        if truth(&time) {
            o.extend([b"@", extract(&time, 2, 3), b":", extract(&time, 4, 5)].concat());
            if truth(extract(&time, 6, 7)) { o.extend([b":", extract(&time, 6, 7)].concat()) }
        }
        o
    }
}
