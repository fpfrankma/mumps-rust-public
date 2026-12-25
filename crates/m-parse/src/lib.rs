//! M source to a syntax tree. No evaluation here.
//!
//! A line that does not parse is not fatal: the bad command becomes `CmdKind::Error`, which raises its error only when
//! it is reached, as YottaDB does. Dialect: the 1995 standard plus the YottaDB extensions that VistA needs.

pub mod ast;
pub mod leaks;
pub mod parse;

mod cmd;
mod dev;
mod expr;
mod fold;
mod intern;
mod line;
mod names;
mod pat;
pub mod print;
mod scan;

#[doc(hidden)]
pub use names::all_names;

pub use ast::*;
pub use parse::*;
