//! Patterns go through m-value's reader, which joins items as YottaDB does. Answers from the oracle.

use m_parse::ast::*;
use m_parse::{check_routine, parse_commands, parse_pattern_text};
use m_value::pattern::matches;

/// The fixed pattern in ` W "..."?pattern`.
fn in_source(pattern: &str) -> m_value::pattern::Pattern {
    let cmds = parse_commands(format!("W A?{pattern}").as_bytes()).unwrap();
    let CmdKind::Write(args) = &cmds[0].kind else { panic!() };
    let Arg::One { v: IoArg::Text(Expr::Match { pat: PatRef::Fixed(p), .. }), .. } = &args[0] else { panic!() };
    p.clone()
}

/// A repeated group without a maximum forgets the length of its one item. Joining twice would change other patterns.
#[test]
fn groups_are_joined_once() {
    for (p, yes) in [("2.(2L)", true), (".(2L)", false), ("1(2.(2L))", true)] {
        assert_eq!(matches(&in_source(p), b"aaaaa"), yes, "{p} in source");
        assert_eq!(matches(&parse_pattern_text(p.as_bytes()).unwrap(), b"aaaaa"), yes, "{p} in an indirection");
        assert_eq!(in_source(p), m_value::pattern::parse(p.as_bytes()).unwrap().0);
    }
}

/// Codes without a meaning are for sites to define: the routine compiles. Only Y and Z are refused.
#[test]
fn codes_without_a_meaning() {
    for c in 'A'..='Z' {
        let found = check_routine(b"T", format!(" W A?1{c}").as_bytes()).1;
        let text = parse_pattern_text(format!("1{c}").as_bytes());
        if c < 'Y' {
            assert!(found.is_empty() && text.is_ok(), "{c}");
        } else {
            assert_eq!((found[0].at, found[0].code.name), (6, "PATCLASS"), "{c}");
            assert_eq!(text.unwrap_err().code.name, "PATCLASS");
        }
    }
}
