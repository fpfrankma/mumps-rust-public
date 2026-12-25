//! What YottaDB's compiler says about 13,000 single lines: every command, function and special variable in many shapes,
//! and the odd forms that were looked into one by one. `tools/lines.py` asked it.

use m_parse::{check_routine, print};

/// Where we still differ, and why. All others must agree in errors and columns, and these must not.
const KNOWN: [&str; 11] = [
    // YottaDB works out constant functions while it compiles, and passes over the `)` behind a false IF
    " I $C(65)=1) D", " I $E(\"ABC\")=1) D", " I $A(\"A\")=1) D", " I $P(\"A\",1)=2) D", " G A:$C(65)=\"A\")", " G A:$C(49))",
    " G A:$E(\"12\"))", " G A:$A(\"A\"))", " G A:$E(\"1\"))",
    // A string without end, right behind the postcondition of a jump that always happens
    " G A:1\"a",
    // One column off
    " O 1::::\"A\"",
];

fn latin1(b: &[u8]) -> String { b.iter().map(|c| *c as char).collect() }

#[test]
fn lines_agree_with_yottadb() {
    let data = include_bytes!("data/lines-ydb.tsv");
    let (mut n, mut wrong) = (0, vec![]);
    for row in data.split(|c| *c == b'\n').filter(|r| !r.is_empty()) {
        let tab = row.iter().position(|c| *c == b'\t').unwrap();
        let line = &row[tab + 1..];
        // A missing label is no error of the line. YottaDB names it without a place.
        let mut ours: Vec<String> = check_routine(b"T", line).1.iter().filter(|p| p.code.name != "LABELMISSING")
            .map(|p| format!("{}:{}", p.at + 1, p.code.name)).collect();
        let mut ydb: Vec<String> = latin1(&row[..tab]).split(' ').filter(|e| *e != "-" && !e.ends_with(":LABELMISSING")).map(String::from).collect();
        ours.sort();
        ydb.sort();
        n += 1;
        if (ours != ydb) != KNOWN.contains(&latin1(line).as_str()) { wrong.push(format!("{}: ydb {ydb:?}, ours {ours:?}", latin1(line))) }
    }
    assert!(n > 13_000);
    assert!(wrong.is_empty(), "{} of {n} differ\n{}", wrong.len(), wrong.join("\n"));
}

/// The shape of the tree for every construct, looked over by hand once.
#[test]
fn trees() {
    let mut source = "";
    let mut want: Vec<&str> = vec![];
    let check = |source: &str, want: &[&str]| {
        if source.is_empty() { return }
        let got = match m_parse::parse_commands(source.as_bytes()) {
            Ok(c) => c.iter().map(print::cmd).collect(),
            Err(e) => vec![e.code.name.to_string()],
        };
        assert_eq!(got, want, "{source}");
    };
    for l in include_str!("data/trees.txt").lines() {
        match l.strip_prefix("== ") {
            Some(s) => {
                check(source, &want);
                (source, want) = (s, vec![]);
            }
            None => want.push(l),
        }
    }
    check(source, &want);
}
