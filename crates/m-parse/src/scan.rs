//! The cursor over one line, and names.

use crate::ast::{EntryRef, Expr, NameRef, Sym};
use crate::intern::intern;
use m_value::err::codes::STACKOFLOW;
use m_value::{Code, MErr};

/// A syntax error: what and where (byte offset).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bad { pub code: Code, pub at: usize }
pub(crate) type R<T> = Result<T, Bad>;

impl From<Bad> for MErr {
    fn from(b: Bad) -> MErr { MErr::new(b.code) }
}

/// How deep parentheses, subscripts, functions and indirection may nest. YottaDB has no limit of its own and crashes at
/// some thousands. Every level costs stack here, in the interpreter and when the tree is dropped.
pub(crate) const MAX_DEPTH: u32 = 300;
/// How high an expression's tree may grow. `A+B+C` nests to the left, so a long chain is a high tree.
pub(crate) const MAX_HEIGHT: u32 = 2000;

/// A call to a label, for the checks across lines that YottaDB's compiler makes. Only kept when somebody asks.
/// A call of a label in this routine. `args`: where each actual parameter begins, if the label must have formal parameters.
pub(crate) struct LabelUse { pub label: Sym, pub args: Option<Vec<usize>>, pub at: usize }
#[derive(Default)]
pub(crate) struct Notes { pub soft: Vec<Bad>, pub uses: Vec<LabelUse>, /// There was a DO without arguments.
    pub block: bool }

pub(crate) struct P<'a> {
    pub s: &'a [u8],
    pub i: usize,
    pub depth: u32,
    /// Height of the highest tree finished within the expression being read.
    pub height: u32,
    /// How many FORs the command is in.
    pub fors: u32,
    pub notes: Option<Notes>,
}

/// Where to go back to when the first reading of an argument does not fit.
pub(crate) struct Mark { i: usize, height: u32, soft: usize, pub uses: usize }

impl<'a> P<'a> {
    pub fn new(s: &'a [u8]) -> P<'a> { P { s, i: 0, depth: 0, height: 0, fors: 0, notes: None } }
    pub fn mark(&self) -> Mark {
        let (soft, uses) = self.notes.as_ref().map_or((0, 0), |n| (n.soft.len(), n.uses.len()));
        Mark { i: self.i, height: self.height, soft, uses }
    }
    pub fn back(&mut self, m: Mark) {
        (self.i, self.height) = (m.i, m.height);
        self.forget(&m);
    }
    /// Drops what was noted since the mark, but stays here.
    pub fn forget(&mut self, m: &Mark) {
        if let Some(n) = &mut self.notes { n.soft.truncate(m.soft); n.uses.truncate(m.uses); }
    }
    /// An error that waits until the expression is evaluated: YottaDB compiles unknown names, numbers that are too large
    /// and the like into code that raises the error.
    pub fn raise(&mut self, code: Code, at: usize) -> Expr {
        if let Some(n) = &mut self.notes { n.soft.push(Bad { code, at }) }
        Expr::raise(code)
    }
    pub fn note_use(&mut self, to: &EntryRef, args: Option<Vec<usize>>, at: usize) {
        let Some(n) = &mut self.notes else { return };
        let EntryRef { label: Some(NameRef::Name(label)), offset: None, routine: None } = to else { return };
        n.uses.push(LabelUse { label: *label, args, at });
    }
    /// Runs `f` one level deeper.
    pub fn deeper<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        if self.depth >= MAX_DEPTH { return self.bad(STACKOFLOW) }
        self.depth += 1;
        let r = f(self);
        self.depth -= 1;
        r
    }
    /// The byte `n` places ahead, or 0 past the end. A NUL in the source is no token either, so the two may look alike.
    pub fn at(&self, n: usize) -> u8 { self.s.get(self.i + n).copied().unwrap_or(0) }
    pub fn peek(&self) -> u8 { self.at(0) }
    /// At an indirection. `@#` is something else to YottaDB, and never right.
    pub fn indirect(&self) -> bool { self.peek() == b'@' && self.at(1) != b'#' }
    pub fn end(&self) -> bool { self.i >= self.s.len() }
    pub fn eat(&mut self, c: u8) -> bool {
        let yes = !self.end() && self.s[self.i] == c;
        self.i += yes as usize;
        yes
    }
    pub fn bad<T>(&self, code: Code) -> R<T> { Err(Bad { code, at: self.i }) }
    pub fn bad_at<T>(&self, code: Code, at: usize) -> R<T> { Err(Bad { code, at }) }
    pub fn need(&mut self, c: u8, code: Code) -> R<()> { if self.eat(c) { Ok(()) } else { self.bad(code) } }
    /// A blank, a comment or the end: nothing more belongs to this argument list.
    pub fn stop(&self) -> bool { self.end() || matches!(self.peek(), b' ' | b'\t' | b';') }

    fn run(&mut self, from: usize) -> &'a [u8] {
        while self.peek().is_ascii_alphanumeric() { self.i += 1; }
        &self.s[from..self.i]
    }
    /// `%` or a letter, then letters and digits.
    pub fn name(&mut self) -> Option<&'a [u8]> {
        let from = self.i;
        if !starts_name(self.peek()) { return None; }
        self.i += 1;
        Some(self.run(from))
    }
    pub fn sym(&mut self) -> Option<Sym> { self.name().map(intern) }
    /// Like a name, but may also be all digits.
    pub fn label(&mut self) -> Option<Sym> {
        if !self.peek().is_ascii_digit() { return self.sym(); }
        let from = self.i;
        while self.peek().is_ascii_digit() { self.i += 1; }
        // `1E5` and `1.5` are numbers
        if matches!(self.peek(), b'E' | b'.') {
            self.i = from;
            return None;
        }
        Some(intern(&self.s[from..self.i]))
    }
}

/// A byte that begins nothing. It takes the place of a token that a string without an end has spoiled, see `line.rs`.
pub(crate) const NO_TOKEN: u8 = 1;

/// Where the token that begins at `i` ends.
pub(crate) fn token_end(s: &[u8], i: usize) -> usize {
    let mut p = P { i, ..P::new(s) };
    match p.peek() {
        _ if p.end() => i,
        b'"' => { p.quoted(); p.i.max(i + 1) }
        c if starts_name(c) => { p.name(); p.i }
        c if c.is_ascii_digit() || c == b'.' && p.at(1).is_ascii_digit() => { p.number(); p.i }
        _ => i + if s.get(i..i + 2).is_some_and(is_pair) { 2 } else { 1 },
    }
}
/// Bytes that belong to no token outside of strings, form feed excepted.
pub(crate) fn no_token(c: u8) -> bool { matches!(c, 0..=0x0b | 0x0d..=0x1f | b'`' | b'{' | b'}' | b'~' | 0x7f..) }
pub(crate) fn is_pair(two: &[u8]) -> bool {
    matches!(two, b"**" | b"]]" | b"<=" | b">=" | b"'=" | b"'<" | b"'>" | b"'[" | b"']" | b"'&" | b"'!" | b"'?")
}

pub(crate) fn starts_name(c: u8) -> bool { c == b'%' || c.is_ascii_alphabetic() }
