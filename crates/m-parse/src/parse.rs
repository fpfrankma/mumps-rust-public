//! The entry points.

use crate::ast::*;
use crate::dev::Verb;
use crate::line;
use crate::names::{self, Word};
use crate::scan::*;
use m_value::err::codes::*;
use m_value::pattern::Pattern;
use m_value::{MErr, Res};

pub use crate::expr::EXTENSIONS;
pub use crate::intern::{intern, sym_bytes};
pub use crate::line::Problem;

/// Never fails: bad lines carry `CmdKind::Error`.
pub fn parse_routine(name: &[u8], src: &[u8]) -> Routine { line::routine(name, src, None) }
/// The same, with everything YottaDB's compiler would call an error, in the order of the lines.
pub fn check_routine(name: &[u8], src: &[u8]) -> (Routine, Vec<Problem>) {
    let mut found = vec![];
    let r = line::routine(name, src, Some(&mut found));
    (r, found)
}
/// Commands without label or periods, for XECUTE and direct mode.
pub fn parse_commands(src: &[u8]) -> Res<std::rc::Rc<[Cmd]>> { Ok(line::text(src)?) }

/// Reads all of an indirection's text with `f`. Blanks and a comment may follow, and nothing else.
fn whole<T>(src: &[u8], f: impl FnOnce(&mut P) -> R<T>) -> Res<T> {
    let mut p = P::new(src);
    let v = f(&mut p)?;
    while matches!(p.peek(), b' ' | b'\t') { p.i += 1 }
    if p.end() || p.peek() == b';' { Ok(v) } else { Err(MErr::new(INDEXTRACHARS)) }
}

/// What an indirection's text must be. Each entry point fails if anything is left over.
pub fn parse_expr(src: &[u8]) -> Res<Expr> { whole(src, |p| p.expr(EXPR)) }
/// The text of `@x` within an expression. YottaDB takes only a variable there, not any expression.
pub fn parse_var(src: &[u8]) -> Res<Var> { whole(src, |p| p.var(VAREXPECTED)) }
pub fn parse_entryref(src: &[u8]) -> Res<EntryRef> { whole(src, |p| p.entry_ref()) }
pub fn parse_pattern_text(src: &[u8]) -> Res<Pattern> { whole(src, |p| p.pattern()) }
/// Argument indirection: `S @X` parses X's text as the arguments of the same command. `name` is "SET", "DO" and so on.
/// WRITE, IF, XECUTE and HANG take an empty text for no arguments.
pub fn parse_args(name: &str, src: &[u8]) -> Res<CmdKind> {
    let Some((full, word)) = names::command(name.as_bytes()) else { return Err(MErr::new(INVCMD)) };
    if src.is_empty() {
        match word {
            Word::Write => return Ok(CmdKind::Write(vec![])),
            Word::If => return Ok(CmdKind::If(vec![])),
            Word::Xecute => return Ok(CmdKind::Xecute(vec![])),
            Word::Hang => return Ok(CmdKind::Hang(vec![])),
            _ => {}
        }
    }
    let kinds = whole(src, |p| p.given(word, full))?;
    // Only TSTART, TROLLBACK, BREAK and ZGOTO make several commands out of one, and those take no argument indirection.
    kinds.into_iter().next().map(|(_, k)| k).ok_or_else(|| MErr::new(EXPR))
}
/// The text of `@x` in `O dev:@x`, `U dev:@x` or `C dev:@x`: one parameter, or several in parentheses. JOB takes no such
/// indirection; its parameters can be read here all the same.
pub fn parse_params(command: &str, src: &[u8]) -> Res<Vec<DevParam>> {
    whole(src, |p| match command {
        "OPEN" => p.device_params(Verb::Open),
        "USE" => p.device_params(Verb::Use),
        "CLOSE" => p.device_params(Verb::Close),
        _ => p.job_params(),
    })
}
