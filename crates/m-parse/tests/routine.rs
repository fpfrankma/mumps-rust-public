//! Lines of a routine: labels, levels, $TEXT source, and what is left of a bad line. The answers are YottaDB's.

use m_parse::ast::*;
use m_parse::{check_routine, parse_args, parse_expr, parse_params, parse_routine, parse_var, print, sym_bytes};

fn tree(src: &str) -> Vec<String> {
    print::tree(&parse_routine(b"T", src.as_bytes())).lines().map(|l| l.split_once(' ').unwrap().1.to_string()).collect()
}
fn problems(src: &str) -> Vec<(usize, usize, &'static str)> {
    check_routine(b"T", src.as_bytes()).1.iter().map(|p| (p.line + 1, p.at + 1, p.code.name)).collect()
}

#[test]
fn labels_and_levels() {
    assert_eq!(tree("A(B,C) ;; x\n S B=1 D  S C=2\n . S B=1\n . . W 1\n12\tQ\n%A() Q\n01 Q"),
        ["A(B,C)", " (set B 1) (do) (set C 2)", ". (set B 1)", ".. (write 1)", "12 (quit)", "%A() (quit)", "01 (quit)"]);
    let r = parse_routine(b"T", b"A Q\nA W 1\nB Q");
    assert_eq!(r.labels.len(), 2);
    let line = |name: &[u8]| r.labels.iter().find(|(s, _)| *sym_bytes(**s) == *name).map(|(_, i)| *i);
    assert_eq!((line(b"A"), line(b"B")), (Some(0), Some(2)));
}

/// A bad line keeps the commands in front of the error; the rest of the routine is not touched.
#[test]
fn errors_stay_in_their_line() {
    assert_eq!(tree(" W 1 W + W 2\n W 3"), [" (write 1) (ERROR EXPR)", " (write 3)"]);
    assert_eq!(problems(" W 1 W + W 2\n W 3"), [(1, 9, "EXPR")]);
    // What does not belong behind a command takes that command along, with all its arguments
    assert_eq!(tree(" W 1 W 2,3) W 4\n S A=$$F()% W 5"), [" (write 1) (ERROR SPOREOL)", " (ERROR SPOREOL)"]);
    // A FOR goes as a whole, however deep the error sits
    assert_eq!(tree(" W 1 F I=1:1:2 W 2 F J=1:1 W +"), [" (write 1) (ERROR EXPR)"]);
    // Unknown functions wait until they are evaluated
    assert_eq!(tree(" W 1,$ZFOO(1) W 2"), [" (write 1 (RAISE INVFCN)) (write 2)"]);
    assert_eq!(tree("#x\n Q"), [" (ERROR LSEXPECTED)", " (quit)"]);
}

/// What is wrong behind `@x@(` shows when the line runs: YottaDB's compiler wants only matching parentheses.
#[test]
fn late_subscripts() {
    assert_eq!(problems(" S A=@X@(1,+)"), []);
    assert_eq!(tree(" S A=@X@(1,+)"), [" (set A @X@((RAISE EXPR)))"]);
    assert_eq!(problems(" S A=@X@(1"), [(1, 11, "RPARENMISSING")]);
}

#[test]
fn text_keeps_the_source() {
    let r = parse_routine(b"T", b"A\t\tQ ;x\r\n;;y\n");
    assert_eq!(r.lines.len(), 2);
    assert_eq!(r.src[0], b"A  Q ;x\r");
    assert_eq!(r.src[1], b";;y");
}

#[test]
fn calls_to_labels() {
    let found = problems("A D B(1),C,A(2)\nB(X) Q $$B\n");
    // YottaDB gives no place for the first
    assert_eq!((found.len(), found[0].2, found[1]), (2, "LABELMISSING", (1, 14, "FMLLSTMISSING")));
}

/// Indirection of a control variable, and by reference.
#[test]
fn variables_named_at_run_time() {
    let r = parse_routine(b"T", b" F @X@(1)=1:1:3 D F(.@X)");
    let CmdKind::ForInd { var, args, body } = &r.lines[0].cmds[0].kind else { panic!() };
    assert_eq!((var.subs.as_ref().map(Vec::len), args.len(), body.len()), (Some(1), 1, 1));
    let CmdKind::Do(a) = &body[0].kind else { panic!() };
    let Arg::One { v, .. } = &a[0] else { panic!() };
    assert!(matches!(v.args.as_ref().unwrap()[0], Actual::ByRefInd(_)));
    for (src, want) in [(" F @X", (1, 6, "EQUAL")), (" F @X,B=1", (1, 6, "EQUAL")), (" F ^A=1", (1, 4, "VAREXPECTED")),
        (" D F(.@X+1)", (1, 9, "COMMAORRPAREXP")), (" D F(.^X)", (1, 7, "NAMEEXPECTED")), (" J F(.@X)", (1, 6, "JOBACTREF"))] {
        assert_eq!(problems(src), [want], "{src}");
    }
}

#[test]
fn indirection_texts() {
    let code = |r: Result<String, m_value::MErr>| r.unwrap_or_else(|e| e.code.name.to_string());
    let var = |s: &str| code(parse_var(s.as_bytes()).map(|v| print::var(&v)));
    assert_eq!([var("A(1)"), var("A "), var("A;x"), var("@B"), var("A+1"), var("1"), var("")],
        ["A(1)", "A", "A", "@B", "INDEXTRACHARS", "VAREXPECTED", "VAREXPECTED"]);
    assert_eq!(code(parse_expr(b"1+A").map(|e| print::expr(&e))), "(+ 1 A)");
    let args = |c: &str, s: &str| code(parse_args(c, s.as_bytes()).map(|k| print::kind(&k)));
    assert_eq!(args("SET", "A=1,B=2"), "(set A 1 B 2)");
    assert_eq!(args("DO", "L^R(1):A"), "(do L^R(1):A)");
    assert_eq!(args("WRITE", ""), "(write)");
    assert_eq!(args("SET", "A"), "EQUAL");
    assert_eq!(parse_params("USE", b"(WIDTH=80:NOWRAP)").unwrap().len(), 2);
}
