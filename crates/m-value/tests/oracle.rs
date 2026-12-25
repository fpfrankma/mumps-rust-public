//! Replays the answers that tests/gen/*.py got from YottaDB.
use m_value::err::{by_num, codes};
use m_value::{func, pattern, subs, MErr, Num, Res, Val};
use std::cmp::Ordering;

/// Fields of a data file, with `\xHH` turned back into bytes.
fn rows(name: &str) -> Vec<Vec<Vec<u8>>> {
    let dir = std::env::var("M_VALUE_DATA").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data").into());
    let text = std::fs::read(format!("{dir}/{name}.txt")).unwrap();
    let field = |f: &[u8]| {
        let mut o = vec![];
        let mut i = 0;
        while i < f.len() {
            if f[i] == b'\\' {
                o.push(u8::from_str_radix(std::str::from_utf8(&f[i + 2..i + 4]).unwrap(), 16).unwrap());
                i += 4;
            } else {
                o.push(f[i]);
                i += 1;
            }
        }
        o
    };
    let lines = text.split(|b| *b == b'\n').filter(|l| !l.is_empty());
    lines.map(|l| l.split(|b| *b == b'\t').map(field).collect()).collect()
}

/// Counts cases and keeps the first few that differ.
#[derive(Default)]
struct Tally {
    n: usize,
    bad: Vec<String>,
}
impl Tally {
    fn check(&mut self, what: &[&[u8]], got: &[u8], want: &[u8]) {
        self.n += 1;
        if got != want {
            let show = |b: &[u8]| b.escape_ascii().to_string();
            let what: Vec<_> = what.iter().map(|b| show(b)).collect();
            self.bad.push(format!("{}: got {}, YottaDB says {}", what.join(" | "), show(got), show(want)));
        }
    }
    fn done(self, name: &str, allowed: usize) {
        println!("{name}: {} of {} match", self.n - self.bad.len(), self.n);
        assert!(self.bad.len() <= allowed, "{name}: {} of {} differ\n{}", self.bad.len(), self.n, self.bad[..self.bad.len().min(40)].join("\n"));
    }
}

fn answer<T>(r: Res<T>, f: impl Fn(T) -> Vec<u8>) -> Vec<u8> {
    match r {
        Ok(v) => f(v),
        Err(e) => format!("E:{}", e.code.name).into_bytes(),
    }
}
fn text(r: Res<Val>) -> Vec<u8> { answer(r, |v| v.bytes().into_owned()) }
fn flag(b: bool) -> Vec<u8> { vec![b'0' + b as u8] }

#[test]
fn arithmetic() {
    let mut t = Tally::default();
    for r in rows("arith") {
        // once from text, as M code would, and once from the numeric forms; text can be too large to have one
        let (a, b) = (Val::str(&r[0]), Val::str(&r[1]));
        let number = |v: &Val| v.plus().unwrap_or(v.clone());
        for (a, b) in [(number(&a), number(&b)), (a, b)] {
            let is = |o| answer(a.cmp_num(&b), |c| flag(c == o));
            let got = [text(a.add(&b)), text(a.sub(&b)), text(a.mul(&b)), text(a.div(&b)), text(a.int_div(&b)), text(a.modulo(&b)), is(Ordering::Less), is(Ordering::Greater), flag(a == b)];
            for (i, g) in got.iter().enumerate() {
                t.check(&[&r[0], [&b"+"[..], b"-", b"*", b"/", b"\\", b"#", b"<", b">", b"="][i], &r[1]], g, &r[i + 2]);
            }
        }
    }
    t.done("arithmetic (two forms of each case)", 0);
}

/// Fractional powers use the platform's `pow`. YottaDB uses glibc's; others may differ in a double's last bit.
#[test]
fn powers() {
    let (mut exact, mut float) = (Tally::default(), Tally::default());
    for r in rows("pow") {
        let (a, b) = (Val::str(&r[0]), Val::str(&r[1]));
        let whole = b.num().unwrap().as_i64().is_some_and(|i| i.abs() < 1_000_000);
        let got = text(a.pow(&b));
        (if whole { &mut exact } else { &mut float }).check(&[&r[0], b"**", &r[1]], &got, &r[2]);
    }
    exact.done("whole powers", 0);
    let allowed = if cfg!(target_env = "gnu") { 0 } else { float.n / 200 };
    for b in &float.bad {
        println!("  {b}");
    }
    float.done("fractional powers", allowed);
}

#[test]
fn number_text() {
    let (mut value, mut collation) = (Tally::default(), Tally::default());
    let max = Val::str(format!("{}{}", "9".repeat(18), "0".repeat(29)).as_bytes());
    for r in rows("numtext") {
        let v = Val::str(&r[0]);
        value.check(&[b"+", &r[0]], &text(v.plus()), &r[1]);
        // the largest number sorts before exactly those that are strings
        let is_string = subs::sorts_after(&v, &max);
        collation.check(&[&r[0], b"]] number"], &flag(is_string), &r[2]);
        let (k, m) = (subs::encode(&[v]), subs::encode(&[max.clone()]));
        collation.check(&[&r[0], b"key"], &flag(k > m), &r[2]);
        // $ORDER agrees with ]]; for "" it cannot be asked
        if !r[0].is_empty() {
            collation.check(&[&r[0], b"local"], &r[3], &r[2]);
            collation.check(&[&r[0], b"global"], &r[4], &r[2]);
        }
    }
    value.done("numeric prefixes", 0);
    collation.done("number or string", 0);
}

#[test]
fn order() {
    let mut t = Tally::default();
    for r in rows("order") {
        let (a, b) = (Val::str(&r[0]), Val::str(&r[1]));
        t.check(&[&r[0], b"]]", &r[1]], &flag(subs::sorts_after(&a, &b)), &r[2]);
        t.check(&[&r[1], b"]]", &r[0]], &flag(subs::sorts_after(&b, &a)), &r[3]);
        let first = match subs::encode(&[a]).cmp(&subs::encode(&[b])) {
            Ordering::Less => b"1",
            Ordering::Greater => b"2",
            Ordering::Equal => b"0",
        };
        t.check(&[&r[0], b"$O local", &r[1]], first, &r[4]);
        // YottaDB's globals take no empty subscript unless told to
        if r[5] != b"E:NULSUBSC" {
            t.check(&[&r[0], b"$O global", &r[1]], first, &r[5]);
        }
    }
    t.done("order", 0);
}

#[test]
fn names() {
    let mut t = Tally::default();
    for r in rows("names") {
        let (want, s) = r.split_last().unwrap();
        let v: Vec<_> = s.iter().map(|s| Val::str(s)).collect();
        let got = subs::format_name(b"^AB", &v);
        t.check(&s.iter().map(|x| &x[..]).collect::<Vec<_>>(), &got, want);
        // and back through $QLENGTH and $QSUBSCRIPT
        assert_eq!(func::qlength(&got).unwrap(), s.len() as i64);
        for (i, s) in s.iter().enumerate() {
            assert_eq!(func::qsubscript(&got, i as i64 + 1).unwrap(), *s);
        }
    }
    t.done("names", 0);
}

/// Codes that YottaDB raises only when it meets them, while the parser sees them at once.
fn pattern_answer(s: &[u8], p: &[u8]) -> Vec<u8> {
    let r = pattern::parse(p).and_then(|(q, used)| if used == p.len() { Ok(q) } else { Err(MErr::new(codes::INDEXTRACHARS)) });
    answer(r, |q| flag(pattern::matches(&q, s)))
}

#[test]
fn patterns() {
    let mut t = Tally::default();
    for r in rows("pattern") {
        t.check(&[&r[0], b"?", &r[1]], &pattern_answer(&r[0], &r[1]), &r[2]);
    }
    t.done("patterns", 0);
}

#[test]
fn functions() {
    let mut all = std::collections::BTreeMap::<String, Tally>::new();
    for r in rows("func") {
        let name = String::from_utf8(r[0].clone()).unwrap();
        let (a, want) = (&r[1..r.len() - 1], r.last().unwrap());
        let int = |i: usize| Val::str(&a[i]).int().unwrap();
        let opt = |i: usize| (a[i] != b"-").then(|| int(i));
        let limit = |v: Vec<u8>| if v.len() > m_value::MAX_STRING { b"E:MAXSTRLEN".to_vec() } else { v };
        let number = |i: i64| i.to_string().into_bytes();
        let id = |v: Vec<u8>| v;
        let got = match &name[..] {
            "ascii" => number(func::ascii(&a[0], int(1))),
            "chars" => func::chars(&(0..a.len()).map(int).collect::<Vec<_>>()),
            "extract" => func::extract(&a[0], int(1), int(2)).to_vec(),
            "set_extract" => limit(func::set_extract(&a[0], int(1), int(2), &a[3])),
            "find" => number(func::find(&a[0], &a[1], int(2))),
            "fnumber" => answer(func::fnumber(&Val::str(&a[0]), &a[1], opt(2)), id),
            "justify" => answer(func::justify(&Val::str(&a[0]), int(1), opt(2)), id),
            "pieces" => number(func::pieces(&a[0], &a[1])),
            "piece" => func::piece(&a[0], &a[1], int(2), int(3)).to_vec(),
            "set_piece" => limit(func::set_piece(&a[0], &a[1], int(2), int(3), &a[4])),
            "reverse" => func::reverse(&a[0]),
            "translate" => func::translate(&a[0], &a[1], &a[2]),
            "qlength" => answer(func::qlength(&a[0]), number),
            "qsubscript" => answer(func::qsubscript(&a[0], int(1)), id),
            _ => panic!("{name}"),
        };
        let got = if got.len() <= 5000 { got } else { format!("length {}", got.len()).into_bytes() };
        all.entry(name).or_default().check(&a.iter().map(|x| &x[..]).collect::<Vec<_>>(), &got, want);
    }
    let failed: Vec<_> = all.into_iter().map(|(n, t)| std::panic::catch_unwind(|| t.done(&n, 0)).is_err()).collect();
    assert!(!failed.contains(&true));
}

/// The table agrees with errors that YottaDB really raised.
#[test]
fn errors() {
    let mut t = Tally::default();
    for r in rows("errors") {
        let (cmd, name, ecode, text) = (&r[0], &r[1], &r[2], &r[3]);
        let Some(num) = ecode.split(|b| *b == b'Z').nth(1).and_then(|n| std::str::from_utf8(n).ok()?.trim_end_matches(',').parse().ok()).filter(|n| *n > 1000) else { continue };
        let Some(code) = by_num(num) else {
            t.check(&[cmd], b"not in the table", name);
            continue;
        };
        t.check(&[cmd, b"name"], code.name.as_bytes(), name);
        t.check(&[cmd, b"$ECODE"], MErr::new(code).ecode().as_bytes(), ecode);
        // the fixed parts of the text, in order
        let mut rest = &text[..];
        for part in code.text.split("{}") {
            let part = part.replace('\n', "~");
            match rest.windows(part.len().max(1)).position(|w| w.starts_with(part.as_bytes())) {
                Some(i) => rest = &rest[i + part.len()..],
                None if part.is_empty() => {}
                None => t.check(&[cmd, b"text"], code.text.as_bytes(), text),
            }
        }
    }
    t.done("error codes", 0);
}

#[test]
fn numbers_of_nineteen_digits() {
    assert_eq!(&*Val::from(i64::MAX).bytes(), b"9223372036854775800");
    assert_eq!(&*Val::Int(i64::MAX).bytes(), b"9223372036854775800");
    assert_eq!(Num::from_i64(i64::MIN).trunc_i64(), -9223372036854775800);
    assert!(matches!(Val::from(1_000_000_000_000_000_000), Val::Num(_)));
    assert_eq!(&*Val::Int(i64::MAX).add(&Val::Int(i64::MAX)).unwrap().bytes(), b"18446744073709551600");
}
