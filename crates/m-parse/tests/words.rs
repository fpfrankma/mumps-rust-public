//! Names and abbreviations against YottaDB: every word of up to three letters, every word of four or five letters that it
//! knows, and longer words that were asked one by one. `cargo test --release -- --ignored` tries all 3.7 million short words.

use m_parse::check_routine;
use std::collections::HashMap;

type Answers<'a> = HashMap<(&'a str, &'a str), &'a str>;

fn load(text: &str) -> Answers<'_> {
    let rows = text.lines().map(|l| l.split(' ').collect::<Vec<_>>());
    rows.flat_map(|r| r[2..].iter().map(|w| ((r[0], *w), r[1])).collect::<Vec<_>>()).collect()
}

fn says(line: &str, code: &str) -> bool { check_routine(b"T", line.as_bytes()).1.iter().any(|p| p.code.name == code) }
fn ours(kind: &str, w: &str) -> String {
    let known = |line: String, code| if says(&line, code) { "unknown" } else { "known" }.to_string();
    match kind {
        "F" => known(format!(" S X=${w}(1)"), "INVFCN"),
        "V" => known(format!(" S X=${w}"), "INVSVN"),
        "C" => known(format!(" {w} "), "INVCMD"),
        "J" => known(format!(" J X:{w}"), "JOBPARUNK"),
        _ => {
            let one = |c| {
                let line = format!(" {c} 1:{w}");
                if says(&line, "DEVPARUNK") { '?' } else if says(&line, "DEVPARINAP") { 'n' } else if says(&line, "DEVPARVALREQ") { 'v' } else { 'k' }
            };
            let all: String = ['O', 'U', 'C'].map(one).iter().collect();
            if all == "???" { "unknown".into() } else { all }
        }
    }
}

fn check(answers: &Answers, words: impl Iterator<Item = (&'static str, String)>) {
    let (mut wrong, mut n) = (vec![], 0);
    for (kind, w) in words {
        n += 1;
        let (want, got) = (answers.get(&(kind, &*w)).copied().unwrap_or("unknown"), ours(kind, &w));
        if want != got { wrong.push(format!("{kind} {w}: YottaDB {want}, ours {got}")) }
    }
    wrong.sort();
    assert!(wrong.is_empty(), "{} of {n} wrong\n{}", wrong.len(), wrong[..wrong.len().min(60)].join("\n"));
}

fn all_words(longest: usize) -> impl Iterator<Item = (&'static str, String)> {
    ["F", "V", "C", "J", "D"].into_iter().flat_map(move |kind| {
        let mut words = vec![String::new()];
        let mut from = 0;
        for n in 1..=longest + matches!(kind, "F" | "V" | "C") as usize {
            let to = words.len();
            for i in from..to {
                if n > longest && !words[i].starts_with('Z') { continue }
                for c in 'A'..='Z' { words.push(format!("{}{c}", words[i])) }
            }
            from = to;
        }
        words.into_iter().skip(1).map(move |w| (kind, w))
    })
}
fn listed(a: &Answers<'static>) -> Vec<(&'static str, String)> { a.keys().map(|(k, w)| (*k, w.to_string())).collect() }

#[test]
fn short_words() {
    let a = load(include_str!("data/words.txt"));
    check(&a, listed(&a).into_iter());
    check(&a, all_words(3).filter(|(k, w)| a.contains_key(&(*k, w)) || w.len() < 4));
}
#[test]
fn long_words() {
    let a = load(include_str!("data/long-words.txt"));
    check(&a, listed(&a).into_iter());
}
#[test]
#[ignore = "takes a minute without --release"]
fn all_short_words() { check(&load(include_str!("data/words.txt")), all_words(4)) }
