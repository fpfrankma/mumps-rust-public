//! Things that must hold for every value, tried on many made-up ones. No oracle needed.
use m_value::pattern::{self, PatItem, Pattern};
use m_value::{func, subs, Num, Val};
use std::cmp::Ordering;
use std::time::{Duration, Instant};

/// xorshift: the same numbers in every run.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.below(v.len() as u64) as usize] }

    fn number(&mut self) -> String {
        let n = self.below(20) as usize;
        let mut d: String = (0..n).map(|_| *self.pick(b"0012345678999") as char).collect();
        if self.below(2) == 0 {
            d.insert(self.below(n as u64 + 1) as usize, '.');
        }
        let zeros = "0".repeat(if self.below(4) == 0 { self.below(45) as usize } else { 0 });
        let d = if self.below(2) == 0 { d + &zeros } else { format!(".{zeros}{}", d.replace('.', "")) };
        if self.below(2) == 0 { format!("-{d}") } else { d }
    }
    fn value(&mut self) -> Val {
        match self.below(8) {
            0 => Val::from(self.next() as i64 >> self.below(64)),
            1..=3 => Val::str(self.number().as_bytes()),
            4 => Val::str(self.number().as_bytes()).plus().unwrap_or(Val::Int(7)),
            5 => Val::empty(),
            _ => {
                let n = self.below(6);
                Val::str(&(0..n).map(|_| *self.pick(&[0u8, 1, 2, 255, 254, b'a', b'1', b'.', b'-', b'0'])).collect::<Vec<_>>())
            }
        }
    }
}

#[test]
fn keys_give_the_value_back() {
    let mut r = Rng(1);
    for _ in 0..100_000 {
        let v = r.value();
        let mut k = vec![];
        subs::encode_one(&v, &mut k);
        let len = k.len();
        assert!(k[0] != 0 && k[0] != 0xFF);
        // whatever follows does not matter
        k.extend_from_slice(&[*r.pick(&[0, 1, 0x80, 0xFF]), 7]);
        assert_eq!(subs::decode_one(&k), (v.clone(), len), "{v:?}");
        assert_eq!(subs::len_one(&k), len);
    }
}

#[test]
fn keys_sort_as_lists_of_subscripts() {
    let mut r = Rng(2);
    let mut lists: Vec<Vec<Val>> = (0..60_000).map(|_| (0..r.below(4)).map(|_| r.value()).collect()).collect();
    // near relatives are the interesting neighbours
    for i in 0..lists.len() {
        if i % 3 == 0 {
            let mut l = lists[i].clone();
            l.push(r.value());
            lists.push(l);
        }
    }
    let by_value = |a: &[Val], b: &[Val]| {
        let first = a.iter().zip(b).map(|(x, y)| subs::collate(x, y)).find(|o| o.is_ne());
        first.unwrap_or(a.len().cmp(&b.len()))
    };
    for _ in 0..150_000 {
        let (a, b) = (r.pick(&lists).clone(), r.pick(&lists).clone());
        let (k, l) = (subs::encode(&a), subs::encode(&b));
        assert_eq!(k.cmp(&l), by_value(&a, &b), "{a:?} {b:?}");
        // one key starts with another exactly if it is the same node or below it
        let below = a.len() >= b.len() && a.iter().zip(&b).all(|(x, y)| x == y);
        assert_eq!(k.starts_with(&l), below, "{a:?} {b:?}");
    }
}

#[test]
fn any_bytes_can_be_decoded() {
    let mut r = Rng(3);
    for _ in 0..300_000 {
        let n = r.below(14);
        let k: Vec<u8> = (0..n).map(|_| if r.below(3) == 0 { *r.pick(&[0, 1, 2, 0x7F, 0x80, 0x81, 0xEF, 0xF0, 0xFF]) } else { r.next() as u8 }).collect();
        let (v, len) = subs::decode_one(&k);
        assert!(len <= k.len() && (len > 0 || k.is_empty()));
        let _ = v.bytes();
        assert!(subs::len_one(&k) <= k.len());
    }
}

/// The text of every result is canonical, reads back as the same number, and nothing overflows inside.
#[test]
fn results_are_canonical() {
    let mut r = Rng(4);
    for _ in 0..200_000 {
        let (a, b) = (r.value(), r.value());
        let c = [a.add(&b), a.sub(&b), a.mul(&b), a.div(&b), a.int_div(&b), a.modulo(&b), a.pow(&b), a.plus(), a.minus()];
        for v in c.into_iter().flatten() {
            let t = v.bytes().into_owned();
            let n = Num::parse_canonical(&t).unwrap_or_else(|| panic!("{a:?} {b:?} gives {v:?}"));
            assert_eq!(n, v.num().unwrap());
            assert_eq!(Num::parse_prefix(&t).unwrap(), n);
            assert_eq!(Val::from(n), Val::str(&t));
            assert!(matches!(v, Val::Int(i) if i.abs() < 1_000_000_000_000_000_000) || matches!(v, Val::Num(n) if n.as_i64().is_none()));
        }
        if let (Ok(x), Ok(y)) = (a.num(), b.num()) {
            assert_eq!(x.cmp(y), y.cmp(x).reverse());
            assert_eq!(x.cmp(y) == Ordering::Equal, x == y);
        }
    }
}

/// The same question answered the slow and obvious way: every end that the items can reach from `at`.
fn ends(items: &[(u32, Option<u32>, PatItem)], s: &[u8], at: usize) -> Vec<usize> {
    let mut now = vec![at];
    for (min, max, item) in items {
        let mut out = vec![];
        let mut round = now;
        // after len + min rounds nothing new can come
        for k in 0..=max.unwrap_or(u32::MAX).min(s.len() as u32 + min) {
            if k >= *min {
                out.extend(&round);
            }
            let mut next = vec![];
            for &a in &round {
                match item {
                    PatItem::Class { codes, .. } => {
                        let hit = |b: u8| codes.iter().any(|c| match c {
                            b'A' => b.is_ascii_alphabetic(),
                            b'N' => b.is_ascii_digit(),
                            _ => true,
                        });
                        next.extend(s.get(a).filter(|b| hit(**b)).map(|_| a + 1));
                    }
                    PatItem::Lit(l) => next.extend(s[a..].starts_with(l).then_some(a + l.len())),
                    PatItem::Alt(alts) => alts.iter().for_each(|p| next.extend(ends(&p.0, s, a))),
                }
            }
            next.sort();
            next.dedup();
            round = next;
        }
        out.sort();
        out.dedup();
        now = out;
    }
    now
}

fn random_pattern(r: &mut Rng, depth: u32) -> Pattern {
    let n = 1 + r.below(if depth == 0 { 4 } else { 2 });
    let item = |r: &mut Rng| {
        let min = r.below(3) as u32;
        let max = if r.below(3) == 0 { None } else { Some(min + r.below(3) as u32) };
        let item = match r.below(if depth < 2 { 8 } else { 5 }) {
            0 | 1 => PatItem::Class { codes: vec![*r.pick(b"ANE")], not: false },
            2 => PatItem::Lit(vec![*r.pick(b"ab1")]),
            3 | 4 => PatItem::Lit((0..r.below(4)).map(|_| *r.pick(b"aab")).collect()),
            _ => PatItem::Alt((0..1 + r.below(3)).map(|_| random_pattern(r, depth + 1)).collect()),
        };
        (min, max, item)
    };
    Pattern((0..n).map(|_| item(r)).collect())
}

#[test]
fn matching_agrees_with_the_slow_way() {
    let mut r = Rng(5);
    let mut yes = 0;
    for _ in 0..40_000 {
        let p = random_pattern(&mut r, 0);
        let s: Vec<u8> = (0..r.below(10)).map(|_| *r.pick(b"aaab1")).collect();
        let want = ends(&p.0, &s, 0).contains(&s.len());
        yes += want as u32;
        assert_eq!(pattern::matches(&p, &s), want, "{p:?} on {}", s.escape_ascii());
    }
    assert!(yes > 8_000, "only {yes} matches");
}

#[test]
fn hostile_patterns_end_soon() {
    let a = "a".repeat(20_000);
    let deep = |inner: &str, n: usize| (0..n).fold(inner.to_string(), |p, _| format!(".(1{p})")).replace("(1.", "(.");
    let patterns = [
        ".E1\"a\".E1\"a\".E1\"b\"".to_string(),
        ".E".repeat(200) + "1\"b\"",
        ".(1\"a\",1\"aa\",1\"aaa\")1\"b\"".into(),
        ".(.\"a\",.\"aa\")1\"b\"".into(),
        ".(.(.(.\"a\").\"a\").\"a\")1\"b\"".into(),
        format!(".\"{}\"1\"b\"", "a".repeat(3000)),
        format!(".E1\"{}b\".E", "a".repeat(3000)),
        "4294967295E".into(),
        "4294967295.4294967295\"\"1\"b\"".into(),
        "99999999(1\"\")1\"b\"".into(),
        "9999999(.\"a\")1\"b\"".into(),
        deep(".\"a\"", 40) + "1\"b\"",
        // YottaDB gave no answer to this one within 100 seconds, for a string of 60 characters
        ".A2.(2.\"aba\",1.(4(.NL1A,3.3\"ab\".\"\"\"\")),1LC).\"1\".3P0L1\"b\"".into(),
    ];
    for p in patterns {
        let (q, used) = pattern::parse(p.as_bytes()).unwrap_or_else(|e| panic!("{p}: {}", e.code.name));
        assert_eq!(used, p.len());
        let t = Instant::now();
        assert!(!pattern::matches(&q, a.as_bytes()));
        let t = t.elapsed();
        println!("{t:>10.1?} {}", &p[..p.len().min(60)]);
        // a debug build on a busy machine; a search tree would take years
        assert!(t < Duration::from_secs(5), "{p} took {t:?}");
    }
    // an everyday pattern on a long string: time must grow with the length, not with its square
    let (q, _) = pattern::parse(b".(1AN,1\"--\")").unwrap();
    let t = Instant::now();
    assert!(pattern::matches(&q, "a".repeat(300_000).as_bytes()));
    println!("{:>10.1?} .(1AN,1\"--\") on 300,000 letters", t.elapsed());
    assert!(t.elapsed() < Duration::from_secs(10));
    assert!(pattern::parse("1(".repeat(100_000).as_bytes()).is_err());
}

/// Functions that take bytes from a program must survive all of them.
#[test]
fn nothing_panics() {
    let mut r = Rng(6);
    let far = [i64::MIN, i64::MIN + 1, i32::MIN as i64, -1, 0, 1, 2, 3, i32::MAX as i64, i32::MAX as i64 + 1, i64::MAX];
    for _ in 0..100_000 {
        let text: Vec<u8> = (0..r.below(12)).map(|_| *r.pick(b"^|[](),\"$Cc1230.-_XaE")).collect();
        let _ = func::qlength(&text);
        let _ = func::qsubscript(&text, *r.pick(&far));
        let _ = pattern::parse(&text);
        let v = r.value();
        let (i, j) = (*r.pick(&far), *r.pick(&far));
        func::ascii(&text, i);
        func::extract(&text, i, j);
        func::piece(&text, &text[..text.len().min(1)], i, j);
        func::find(&text, b"C", i);
        let _ = func::fnumber(&v, b",", Some(i.clamp(-5, 50)));
        let _ = func::justify(&v, i.clamp(-5, 50), Some(j));
        let _ = func::fnumber(&v, &text, Some(j).filter(|j| j.unsigned_abs() < 1000));
        let _ = (Val::Int(i).add(&Val::Int(j)), Val::Int(i).mul(&Val::Int(j)), Val::Int(i).minus(), Val::Int(i).cmp_num(&v), Val::Int(i) == v);
    }
    for i in far {
        assert!(func::set_extract(b"abc", i, i64::MAX, b"x").len() <= m_value::MAX_STRING + 2);
        assert!(func::set_piece(b"abc", b",", i, i64::MAX, b"x").len() <= m_value::MAX_STRING + 3);
    }
}

/// Pairs from YottaDB: codes without a meaning are an error only when the match gets to them.
#[test]
fn unknown_pattern_codes() {
    let run = |s: &str, p: &str| pattern::try_matches(&pattern::parse(p.as_bytes()).unwrap().0, s.as_bytes()).map_err(|e| e.args[0].clone());
    for (s, p, want) in [("", "1B", false), ("1", "1N1B", false), ("a", "1\"x\"1B", false), ("a", "1AB", true), ("1", "1AB", false),
        ("a", "1BA", true), ("a", "1(1A,1B)", true), ("abc", "1B", false), ("a", "1Q1B", false), ("a", "1F1G1H1I1J1K1M1O", false)] {
        assert_eq!(run(s, p), Ok(want), "{s}?{p}");
    }
    for (s, p, code) in [("a", ".B", "B"), ("", ".B", "B"), ("1", "1(1A,1B)", "B"), ("a", "1BQ", "BQ"), ("a", "1QB", "BQ"), ("a", "0B1A", "B"), ("a", "1b", "B")] {
        assert_eq!(run(s, p), Err(code.as_bytes().to_vec()), "{s}?{p}");
    }
}

/// Changing a string where it is must give what the functions that build a new one give, and must not touch another holder.
#[test]
fn strings_that_grow_in_place() {
    let mut seed = 7u64;
    let mut next = |n: u64| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) % n };
    for _ in 0..200 {
        let mut v = Val::str(&vec![b'x'; next(600) as usize]);
        let mut want = v.bytes().into_owned();
        let mut held: Vec<(Val, Vec<u8>)> = vec![];
        for i in 0..40u8 {
            if next(3) == 0 { held.push((v.clone(), want.clone())) }
            if next(6) == 0 { held.clear() }
            let most = if next(9) == 0 { 700 } else { 4 };
            let new = vec![b'a' + i % 26; next(most) as usize];
            if next(2) == 0 {
                v.append(&new).unwrap();
                want.extend_from_slice(&new);
            } else {
                let from = next(want.len() as u64 + 20) as i64 - 3;
                let to = from + next(8) as i64 - 2;
                let plain = m_value::func::set_extract(&want, from, to, &new);
                if !v.set_extract(from, to, &new) { v = Val::str(&plain) }
                want = plain;
            }
            assert_eq!(&*v.bytes(), &want[..]);
            assert!(held.iter().all(|(v, was)| *v.bytes() == was[..]));
        }
        assert_eq!(v, Val::str(&want));
        assert_eq!(Val::str(&want), v);
    }
}
#[test]
fn too_long_to_append() {
    let mut v = Val::str(&vec![b'x'; m_value::MAX_STRING - 1]);
    v.append(b"y").unwrap();
    assert!(v.append(b"y").is_err());
    assert_eq!(v.bytes().len(), m_value::MAX_STRING);
    assert!(!v.set_extract(1, 1, b"ab"));
    let mut n = Val::Int(12);
    n.append(b"3").unwrap();
    assert_eq!(n, Val::Int(123));
}
