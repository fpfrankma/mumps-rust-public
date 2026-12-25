//! Variables changed without NEW. That the rules are M's is what harness/leaks.py checks against YottaDB with random routines;
//! here are the places, the exceptions, and what the check stays silent about.

use m_parse::leaks::{calls_out, leaks};
use m_parse::{parse_routine, sym_bytes, Sym};
use std::collections::HashSet;

fn name(s: Sym) -> String { String::from_utf8_lossy(sym_bytes(s)).into_owned() }
/// "line:column variable < labels" with lines and columns from 1. `called`: labels that other routines call.
fn found(src: &str, called: &[&str]) -> Vec<String> {
    let r = parse_routine(b"T", src.as_bytes());
    let called: HashSet<_> = r.lines.iter().filter_map(|l| l.label).filter(|l| called.contains(&name(*l).as_str())).map(Some).collect();
    leaks(&r, &called).iter().map(|l| format!("{}:{} {} < {}", l.at.line + 1, l.at.col + 1, name(l.name), l.through.iter().map(|s| name(*s)).collect::<Vec<_>>().join(" "))).collect()
}

#[test]
fn helpers_may_change_what_their_callers_newed() {
    let src = "T N A D SUB Q\nSUB S A=1,B=2 Q";
    assert_eq!(found(src, &[]), ["2:5 B < T"]);
    // From outside nobody has NEWed A.
    assert_eq!(found(src, &["SUB"]), ["2:5 A < SUB", "2:5 B < T SUB"]);
    // By reference: the parameter stands for the caller's variable.
    assert_eq!(found("T N A D F(.A),F(.B),F(C) Q\nF(X) S X=1 Q", &[]), ["1:7 B < T"]);
    assert_eq!(found("T N A D F(.A),F(.B) Q\nF(X) N X S X=1 Q", &[]), Vec::<String>::new());
    assert_eq!(found("T W $$F(.B) Q\nF(X) S X=1 Q X", &[]), ["1:3 B < T"]);
}

#[test]
fn blocks_jumps_and_the_next_label() {
    assert_eq!(found("T D  S A=1 Q\n . N A,B S A=1,B=1\n . S C=1 Q\n . S D=1", &[]), ["1:6 A < T", "3:4 C < T"]);
    assert_eq!(found("T N A G U\nU S A=1,B=1\nV S C=1 Q\n S D=1", &[]), ["2:3 B < T", "3:3 C < T"]);
    // Below an IF nobody knows whether its NEW has run.
    assert_eq!(found("T I X N A S A=1\n S A=2 Q", &[]), ["2:2 A < T"]);
    assert_eq!(found("T N:X A S A=1\n S A=2 Q", &[]), ["2:2 A < T"]);
    assert_eq!(found("T F I=1,2 N A S A=1\n S A=2 Q", &[]), ["1:3 I < T"]);
}

#[test]
fn all_ways_to_change_a_variable() {
    assert_eq!(found("T S (A,B(1))=1,$P(C,1)=2,$E(D)=3,^G=4 R E,*F:1 M H=^G F I=1:1:2 W I", &[]),
        ["1:3 A < T", "1:3 B < T", "1:3 C < T", "1:3 D < T", "1:39 E < T", "1:39 F < T", "1:48 H < T", "1:55 I < T"]);
    // KILL takes a variable away, but tidying up is what it is there for.
    assert_eq!(found("T K A,^G N (B) S B=1,C=1 Q", &[]), ["1:16 B < T"]);
    assert_eq!(found("T N  S A=1 Q\nU N @X S A=1 Q", &[]), Vec::<String>::new());
}

#[test]
fn what_is_meant() {
    assert_eq!(found("T ;ZEXCEPT: A,%B - for the caller, C\n S A=1,%B=1,C=1 Q\nU S A=1 Q", &[]), ["2:2 C < T", "3:3 A < U"]);
    // A job has variables of its own.
    assert_eq!(found("T J U Q\nU S A=1 D V Q\nV S B=1 Q", &[]), Vec::<String>::new());
    // Two that only call each other are entered somehow.
    assert_eq!(found("T Q\nU S A=1 D:A V Q\nV D U Q", &[]), ["2:3 A < U"]);
}

#[test]
fn calls_to_other_routines() {
    let r = parse_routine(b"T", b"T D A^X,^Y,U,B^T F I=1,2 W $$C^X(1) G @D^X\nU J E^Z Q");
    let mut out: Vec<_> = calls_out(&r).into_iter().map(|(r, l)| format!("{}^{}", l.map_or(String::new(), name), name(r))).collect();
    out.sort();
    assert_eq!(out, ["A^X", "C^X", "^X", "^Y"]);
}
