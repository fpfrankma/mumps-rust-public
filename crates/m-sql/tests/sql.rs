//! Queries on a small dictionary made here. That the rules are FileMan's is what harness/sql.py shows, on all of VistA; this is
//! about SQL, names and messages, and about conflicts with writers.

use m_sql::{query, tabs};
use m_store::{Bytes, MemStore, SRes, Store};
use m_value::{subs::encode, Val};
use std::sync::atomic::{AtomicUsize, Ordering};

fn set(s: &dyn Store, name: &str, subs: &[&str], v: &str) {
    s.set(9, name.as_bytes(), &encode(&subs.iter().map(|x| Val::str(x.as_bytes())).collect::<Vec<_>>()), v.as_bytes()).unwrap()
}
fn file(s: &dyn Store, n: &str, title: &str, global: &str, fields: &[(&str, &str)]) {
    set(s, "DIC", &[n, "0"], &format!("{title}^{n}"));
    set(s, "DIC", &[n, "0", "GL"], global);
    set(s, "DD", &[n, "0"], "FIELD");
    for (f, node) in fields { set(s, "DD", &[n, f, "0"], node) }
}

fn zoo() -> MemStore {
    let s = MemStore::new();
    set(&s, "DD", &["DD"], "S Y=$$FMTE^DILIBF(Y,\"5U\")");
    file(&s, "100", "ANIMAL", "^ZOO(1,", &[
        (".001", "NUMBER^NJ5,0^^ "),
        (".01", "NAME^RF^^0;1"),
        ("1", "SEX^S^M:MALE;F:FEMALE;^0;2"),
        ("2", "BORN^D^^0;3"),
        ("3", "WEIGHT (KG)^NJ6,2^^0;4"),
        ("4", "HOUSE^P200'^HOUSE(^0;5"),
        ("5", "NOTE^F^^1;E1,5"),
        ("6", "2ND NAME^F^^1;E6,10"),
        ("7", "VISITS^100.07^^2;0"),
        ("8", "STORY^100.08^^3;0"),
        ("9", "AGE^CJ3^^ ; ^X \"anything\""),
        ("10", "TAG^F^^0;6"),
        ("11", "TAG^F^^0;7"),
        ("12", "IEN^F^^0;8"),
        ("13", "CODE^FO^^0;9"),
        ("14", "KEEPER^V^^0;10"),
    ]);
    set(&s, "DD", &["100", "13", "2"], "S Y=\"X\"_Y");
    set(&s, "DD", &["100.07", ".01", "0"], "VISIT^D^^0;1");
    set(&s, "DD", &["100.08", ".01", "0"], "STORY^W^^0;1");
    file(&s, "200", "HOUSE", "^HOUSE(", &[(".01", "NAME^RF^^0;1"), ("1", "PART OF^P200'^HOUSE(^0;2")]);
    file(&s, "300", "TWIN", "^TW(1,", &[(".01", "NAME^F^^0;1")]);
    file(&s, "301", "TWIN", "^TW(2,", &[(".01", "NAME^F^^0;1")]);
    file(&s, "302", "GONE", "", &[(".01", "NAME^F^^0;1")]);
    file(&s, "400", "SECRET", "^SEC(", &[(".01", "NAME^FO^^0;1"), ("1", "OTHER^P400'^SEC(^0;2")]);
    set(&s, "DD", &["400", ".01", "2"], "S Y=$$X^Y");
    set(&s, "SEC", &["1", "0"], "A^1");
    set(&s, "HOUSE", &["0"], "HOUSE^200^2^2");
    set(&s, "HOUSE", &["1", "0"], "NORTH^2");
    set(&s, "HOUSE", &["2", "0"], "SOUTH");
    for (i, zero, one) in [
        ("1", "LEO^M^3100412.0830^190.5^1^a^b^c^d^2;HOUSE(", "tame       "),
        ("2", "ADA^F^3121100^0095^2^^^^^7;HOUSE(", "     TWO"),
        ("3", "BO^X^3000000^light^9", ""),
        ("4.5", "Tab\tnew\nline\\^^^^", ""),
        ("10", "ZED^F^^20", ""),
    ] {
        set(&s, "ZOO", &["1", i, "0"], zero);
        if !one.is_empty() { set(&s, "ZOO", &["1", i, "1"], one) }
    }
    set(&s, "ZOO", &["1", "0"], "ANIMAL^100^10^5");
    set(&s, "ZOO", &["1", "B", "LEO", "1"], "");
    s
}

/// The rows, with `|` between values and `/` between rows.
fn ask(q: &str) -> String {
    match query(&zoo(), 1, q) {
        Ok(a) => a.rows.iter().map(|r| r.iter().map(|v| String::from_utf8_lossy(v)).collect::<Vec<_>>().join("|")).collect::<Vec<_>>().join("/"),
        Err(e) => format!("! {e}"),
    }
}
fn all(cases: &[(&str, &str)]) { for (q, want) in cases { assert_eq!(ask(q), *want, "{q}") } }

#[test]
fn rows() {
    all(&[
        ("SELECT name FROM animal", "LEO/ADA/BO/Tab\tnew\nline\\/ZED"),
        ("select ien, number, name from animal where ien = 4.50", "4.5|4.5|Tab\tnew\nline\\"),
        ("select name from animal where ien = 5", ""),
        ("select name from animal where ien = 0", ""),
        ("select name from animal where ien = -1", ""),
        ("select name from animal where ien > 2 and ien <= 10 and name <> 'BO'", "Tab\tnew\nline\\/ZED"),
        ("SELECT NAME FROM \"animal\" WHERE Sex='F' ORDER BY Name DESC;", "ZED/ADA"),
        ("select count(*) from animal", "5"),
        ("select count(*) from animal where sex is null", "1"),
        ("select count(*) from animal where sex is not null limit 0", ""),
        ("select name from animal limit 2", "LEO/ADA"),
        ("select name from animal order by name limit 2", "ADA/BO"),
        ("select name from animal where name = 'O''HARA'", ""),
    ]);
}

#[test]
fn comparing() {
    all(&[
        // 0095 is a number; `light` is not, and comes after the numbers; nothing at all comes last.
        ("select name, weight_kg from animal order by weight_kg", "ZED|20/ADA|0095/LEO|190.5/BO|light/Tab\tnew\nline\\|"),
        ("select name from animal order by weight_kg desc limit 3", "Tab\tnew\nline\\/BO/LEO"),
        ("select name from animal where weight_kg = 95", "ADA"),
        ("select name from animal where weight_kg > 20", "LEO/ADA"),
        ("select name from animal where weight_kg <> 20", "LEO/ADA/BO"),
        ("select name from animal where weight_kg >= '95.0'", "LEO/ADA"),
        ("select name from animal where born < 3100412.09 and born > 3000000", "LEO"),
        ("select name from animal where house = 9", "BO"),
        // Text goes by bytes, so small letters come last.
        ("select name from animal where name > 'M' order by name", "Tab\tnew\nline\\/ZED"),
        ("select sex, name from animal order by sex, name desc", "F|ZED/F|ADA/M|LEO/X|BO/|Tab\tnew\nline\\"),
    ]);
}

#[test]
fn readable() {
    all(&[
        ("select sex, sex_text from animal where ien < 4", "M|MALE/F|FEMALE/X|"),
        ("select born, born_text from animal where ien < 4", "3100412.0830|APR 12,2010@08:30/3121100|NOV 2012/3000000|2000"),
        // A house that is part of another one keeps its own name.
        ("select house_text from animal where ien < 4", "NORTH/SOUTH/"),
        ("select keeper, keeper_text from animal where ien < 4", "2;HOUSE(|SOUTH/7;HOUSE(|/|"),
        ("select name from animal where sex_text = 'FEMALE' order by house_text", "ADA/ZED"),
        ("select note, _2nd_name from animal where ien < 4", "tame |/|TWO/|"),
        ("select code from animal where ien = 1", "d"),
        ("select code_text from animal", "! only M code can make field 13 of file 100 readable; its stored value can be read"),
        ("select name from secret where other_text = 'A'", "! only M code can make field .01 of file 400 readable; its stored value can be read"),
    ]);
}

#[test]
fn names() {
    all(&[
        ("select tag_10, tag_11, ien_12, ien from animal where ien = 1", "a|b|c|1"),
        ("select tag from animal", "! animal has no single column tag; choose tag_10 or tag_11"),
        ("select name from twin", "! several files are called twin; choose twin_300 or twin_301"),
        ("select count(*) from twin_301", "0"),
        ("select name from gone", "! gone, file 302, cannot be read: no global is named for it"),
        ("select name from animals", "! there is no table animals; SHOW TABLES lists them"),
        ("select nam from animal", "! animal has no column nam; SHOW COLUMNS FROM animal lists them"),
        ("select visits from animal", "! visits cannot be read yet: it is a table inside each record"),
        ("select story from animal", "! story cannot be read yet: it is a text of several lines"),
        ("select age from animal", "! age cannot be read yet: it is computed by M code"),
        ("show tables", "animal|100|ANIMAL|/house|200|HOUSE|/secret|400|SECRET|/twin_300|300|TWIN|/twin_301|301|TWIN|/|302|GONE|no global is named for it"),
        ("show columns from house", "ien||number|/name|.01|text|/part_of|1|pointer|/part_of_text|1|readable text|"),
    ]);
    let star = query(&zoo(), 1, "select * from animal where ien = 1").unwrap();
    assert_eq!(star.columns.join(" "), "ien number name sex born weight_kg house note _2nd_name tag_10 tag_11 ien_12 code keeper");
    assert_eq!(star.rows[0].len(), 14);
}

#[test]
fn what_is_not_there() {
    all(&[
        ("delete from animal", "! DELETE: the database can only be read"),
        ("", "! a query begins with SELECT or SHOW"),
        ("select name from animal join house", "! JOIN is not there yet"),
        ("select name from animal, house", "! a query can only have one table yet"),
        ("select name from animal where sex = 'M' or sex = 'F'", "! OR is not there yet"),
        ("select name from animal where name like 'A%'", "! LIKE is not there yet"),
        ("select name from animal group by name", "! GROUP is not there yet"),
        ("select max(name) from animal", "! MAX() is not there yet"),
        ("select count(name) from animal", "! only COUNT(*) is there yet"),
        ("select distinct name from animal", "! DISTINCT is not there yet"),
        ("select name from animal where (sex = 'M')", "! parentheses are not there yet"),
        ("select name from animal where name = sex", "! a column can only be compared with a value yet, and text goes in single quotes"),
        ("select name from animal where name = \"LEO\"", "! a column can only be compared with a value yet, and text goes in single quotes"),
        ("select name from animal where name = null", "! nothing is equal to NULL; write IS NULL or IS NOT NULL"),
        ("select name from animal where name = ''", "! an empty name is NULL; write IS NULL or IS NOT NULL"),
        ("select name from animal where name = 5", "! name is text; write '5'"),
        ("select name from animal where born = 'APR 12'", "! born is a date, and 'APR 12' is no number"),
        ("select name from animal where name = 'LEO", "! the closing ' is missing"),
        ("select name from animal limit 1.5", "! a whole number is expected, not 1.5"),
        ("select name from animal limit -1", "! a whole number is expected, not -"),
        ("select name from animal; select name from house", "! the end is expected, not select"),
        ("select from animal", "! a column is expected, not FROM; if one is called that, put it in double quotes"),
        ("select name from animal order by group", "! a column is expected, not GROUP; if one is called that, put it in double quotes"),
        ("select name from animal order by \"group\"", "! animal has no column group; SHOW COLUMNS FROM animal lists them"),
        ("select name from animal where", "! a column is expected after the last word"),
        ("select 2nd_name from animal", "! 2nd_name is neither a number nor a name"),
    ]);
}

#[test]
fn output() {
    let a = query(&zoo(), 1, "select ien, name, sex from animal where ien = 4.5").unwrap();
    assert_eq!(String::from_utf8(tabs(&a)).unwrap(), "ien\tname\tsex\n4.5\tTab\\tnew\\nline\\\\\t\n");
}

/// Dates are M code in the dictionary. A format that is not known is refused, never guessed.
#[test]
fn another_date_format() {
    let s = zoo();
    set(&s, "DD", &["DD"], "S Y=$$FMTE^DILIBF(Y,\"1\")");
    assert_eq!(query(&s, 1, "select born_text from animal where ien = 1").unwrap().rows[0][0], b"Apr 12, 2010@08:30");
    set(&s, "DD", &["DD"], "S Y=$$OURS^SITE(Y)");
    assert!(query(&s, 1, "select born_text from animal").unwrap_err().contains("a way of its own"));
    assert_eq!(query(&s, 1, "select born from animal where ien = 1").unwrap().rows[0][0], b"3100412.0830");
}

/// Somebody else writes while the query reads: the first two tries see the middle of a change, the answer must not.
struct Busy { s: MemStore, writes: AtomicUsize }
impl Store for Busy {
    fn get(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<Option<Bytes>> {
        let r = self.s.get(job, name, key);
        if name == b"ZOO" && self.writes.load(Ordering::SeqCst) < 2 {
            let n = self.writes.fetch_add(1, Ordering::SeqCst);
            for i in ["1", "2"] { set(&self.s, "ZOO", &["1", i, "0"], &format!("NEW{n}")) }
        }
        r
    }
    fn data(&self, job: u32, name: &[u8], key: &[u8]) -> SRes<u8> { self.s.data(job, name, key) }
    fn order(&self, job: u32, name: &[u8], parent: &[u8], last: &[u8], back: bool) -> SRes<Option<Bytes>> { self.s.order(job, name, parent, last, back) }
    fn query(&self, job: u32, name: &[u8], key: &[u8], back: bool) -> SRes<Option<(Bytes, Bytes)>> { self.s.query(job, name, key, back) }
    fn order_name(&self, job: u32, name: &[u8], back: bool) -> SRes<Option<Bytes>> { self.s.order_name(job, name, back) }
    fn t_start(&self, job: u32) -> SRes<()> { self.s.t_start(job) }
    fn t_commit(&self, job: u32) -> SRes<()> { self.s.t_commit(job) }
    fn t_rollback(&self, job: u32, to_level: u32) -> SRes<()> { self.s.t_rollback(job, to_level) }
    fn t_level(&self, job: u32) -> u32 { self.s.t_level(job) }
    fn end_job(&self, job: u32) { self.s.end_job(job) }
    fn set(&self, _: u32, _: &[u8], _: &[u8], _: &[u8]) -> SRes<()> { panic!("a query wrote") }
    fn kill(&self, _: u32, _: &[u8], _: &[u8]) -> SRes<()> { panic!("a query wrote") }
    fn kill_node(&self, _: u32, _: &[u8], _: &[u8]) -> SRes<()> { panic!("a query wrote") }
    fn update(&self, _: u32, _: &[u8], _: &[u8], _: &mut dyn FnMut(Option<&[u8]>) -> Bytes) -> SRes<Bytes> { panic!("a query wrote") }
}
#[test]
fn one_moment() {
    let s = Busy { s: zoo(), writes: AtomicUsize::new(0) };
    let a = query(&s, 1, "select name from animal limit 2").unwrap();
    assert_eq!(a.rows, [[b"NEW1".to_vec()], [b"NEW1".to_vec()]]);
    assert_eq!((s.writes.load(Ordering::SeqCst), s.t_level(1)), (2, 0));
}
