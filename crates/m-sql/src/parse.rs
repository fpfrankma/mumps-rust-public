//! The part of SQL that is here. What is not here gets a message that says so.

#[derive(Debug, PartialEq)]
pub enum Ask { Tables, Columns(String), Select(Select) }

#[derive(Debug, PartialEq)]
pub struct Select {
    pub what: What,
    pub table: String,
    pub conditions: Vec<Condition>,
    /// Column, and whether from the end.
    pub order: Vec<(String, bool)>,
    pub limit: Option<usize>,
}
#[derive(Debug, PartialEq)]
pub enum What { All, Count, Columns(Vec<String>) }

#[derive(Debug, PartialEq)]
pub struct Condition { pub column: String, pub test: Test }
#[derive(Debug, PartialEq)]
pub enum Test { Null(bool), Compare(Op, Literal) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op { Eq, Ne, Lt, Gt, Le, Ge }
#[derive(Debug, PartialEq)]
pub enum Literal { Number(String), Text(Vec<u8>) }

#[derive(Clone, Debug, PartialEq)]
enum Token {
    /// In lower case, and whether it stood in double quotes.
    Word(String, bool),
    Number(String),
    Text(Vec<u8>),
    Sign(&'static str),
}

type Res<T> = Result<T, String>;

const SIGNS: [&str; 16] = ["<>", "!=", "<=", ">=", "=", "<", ">", "(", ")", ",", "*", ";", ".", "+", "-", "/"];
/// Words that cannot be a table or a column unless they are in double quotes.
const RESERVED: [&str; 14] = ["select", "from", "where", "and", "or", "not", "is", "null", "order", "by", "limit", "group", "join", "as"];

fn tokens(q: &str) -> Res<Vec<Token>> {
    let (mut out, mut rest) = (vec![], q.trim_start());
    while let Some(c) = rest.chars().next() {
        let taken = |f: fn(char) -> bool| rest.find(|c| !f(c)).unwrap_or(rest.len());
        let n = if c == '\'' || c == '"' {
            let (t, n) = quoted(rest, c)?;
            out.push(if c == '"' { Token::Word(t, true) } else { Token::Text(t.into_bytes()) });
            n
        } else if c.is_ascii_digit() || c == '.' && rest[1..].starts_with(|c: char| c.is_ascii_digit()) {
            let n = taken(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_');
            if !is_number(rest[..n].as_bytes()) { return Err(format!("{} is neither a number nor a name", &rest[..n])) }
            out.push(Token::Number(rest[..n].into()));
            n
        } else if c.is_ascii_alphabetic() || c == '_' {
            let n = taken(|c| c.is_ascii_alphanumeric() || c == '_');
            out.push(Token::Word(rest[..n].to_ascii_lowercase(), false));
            n
        } else {
            let s = SIGNS.iter().find(|s| rest.starts_with(**s)).ok_or(format!("{c} means nothing here"))?;
            if rest.starts_with("--") { return Err("comments are not there yet".into()) }
            out.push(Token::Sign(s));
            s.len()
        };
        rest = rest[n..].trim_start();
    }
    Ok(out)
}
/// What stands between quotes, where two stand for one, and how long it is with them.
fn quoted(t: &str, q: char) -> Res<(String, usize)> {
    let (mut o, mut it) = (String::new(), t.char_indices().skip(1).peekable());
    while let Some((i, c)) = it.next() {
        if c != q { o.push(c) } else if it.next_if(|n| n.1 == q).is_some() { o.push(q) } else { return Ok((o, i + 1)) }
    }
    Err(format!("the closing {q} is missing"))
}

/// Digits with at most one point, and maybe a sign.
pub fn is_number(t: &[u8]) -> bool {
    let t = t.strip_prefix(b"-").or(t.strip_prefix(b"+")).unwrap_or(t);
    t.iter().any(u8::is_ascii_digit) && t.iter().all(|c| c.is_ascii_digit() || *c == b'.') && t.iter().filter(|c| **c == b'.').count() < 2
}

struct Parser { t: Vec<Token>, at: usize }

pub fn parse(q: &str) -> Res<Ask> {
    let mut p = Parser { t: tokens(q)?, at: 0 };
    let ask = if p.word("show") { p.show()? } else if p.word("select") { Ask::Select(p.select()?) } else {
        return Err(match p.peek() {
            Some(Token::Word(w, false)) if ["insert", "update", "delete", "create", "drop", "alter", "truncate", "merge"].contains(&&w[..]) => {
                format!("{}: the database can only be read", w.to_uppercase())
            }
            _ => "a query begins with SELECT or SHOW".into(),
        });
    };
    p.sign(";");
    if p.at < p.t.len() { return Err(p.odd("the end")) }
    Ok(ask)
}

impl Parser {
    fn peek(&self) -> Option<&Token> { self.t.get(self.at) }
    fn is(&self, w: &str) -> bool { matches!(self.peek(), Some(Token::Word(t, false)) if t == w) }
    fn word(&mut self, w: &str) -> bool { let y = self.is(w); self.at += y as usize; y }
    fn sign(&mut self, s: &str) -> bool { let y = matches!(self.peek(), Some(Token::Sign(t)) if *t == s); self.at += y as usize; y }
    fn need(&mut self, w: &str) -> Res<()> { if self.word(w) { Ok(()) } else { Err(self.odd(&w.to_uppercase())) } }

    /// Something else was expected. For parts of SQL that are not here it says that.
    fn odd(&self, wanted: &str) -> String {
        const MISSING: [&str; 22] = ["join", "inner", "left", "right", "full", "cross", "group", "having", "union", "intersect", "except", "or",
            "not", "like", "in", "between", "distinct", "as", "offset", "nulls", "exists", "case"];
        let (found, w) = match self.peek() {
            None => return format!("{wanted} is expected after the last word"),
            Some(Token::Word(w, q)) => (w.clone(), if *q { "" } else { w }),
            Some(Token::Number(n)) => (n.clone(), ""),
            Some(Token::Text(t)) => (format!("'{}'", String::from_utf8_lossy(t)), ""),
            Some(Token::Sign(s)) => (s.to_string(), ""),
        };
        if MISSING.contains(&w) { return format!("{} is not there yet", w.to_uppercase()) }
        format!("{wanted} is expected, not {found}")
    }
    fn name(&mut self, what: &str) -> Res<String> {
        match self.peek() {
            Some(Token::Word(w, q)) if *q || !RESERVED.contains(&&w[..]) => { let w = w.clone(); self.at += 1; Ok(w) }
            Some(Token::Word(w, _)) => Err(format!("{what} is expected, not {}; if one is called that, put it in double quotes", w.to_uppercase())),
            _ => Err(self.odd(what)),
        }
    }
    fn list<T>(&mut self, one: fn(&mut Parser) -> Res<T>) -> Res<Vec<T>> {
        let mut v = vec![one(self)?];
        while self.sign(",") { v.push(one(self)?) }
        Ok(v)
    }

    fn show(&mut self) -> Res<Ask> {
        if self.word("tables") { return Ok(Ask::Tables) }
        if !self.word("columns") { return Err(self.odd("TABLES or COLUMNS FROM a table")) }
        self.need("from")?;
        Ok(Ask::Columns(self.name("a table")?))
    }
    fn select(&mut self) -> Res<Select> {
        let what = self.what()?;
        self.need("from")?;
        let table = self.name("a table")?;
        if matches!(self.peek(), Some(Token::Sign(",") | Token::Word(_, true))) { return Err("a query can only have one table yet".into()) }
        let mut s = Select { what, table, conditions: vec![], order: vec![], limit: None };
        if self.word("where") {
            s.conditions.push(self.condition()?);
            while self.word("and") { s.conditions.push(self.condition()?) }
        }
        if self.word("order") {
            self.need("by")?;
            if s.what == What::Count { return Err("COUNT(*) gives one row, there is nothing to order".into()) }
            s.order = self.list(|p| {
                let c = p.name("a column")?;
                let back = p.word("desc");
                if !back { p.word("asc"); }
                Ok((c, back))
            })?;
        }
        if self.word("limit") {
            let n = match self.peek() { Some(Token::Number(n)) => n.parse().ok(), _ => None };
            s.limit = Some(n.ok_or_else(|| self.odd("a whole number"))?);
            self.at += 1;
        }
        Ok(s)
    }
    fn what(&mut self) -> Res<What> {
        if self.sign("*") { return Ok(What::All) }
        let function = matches!(self.t.get(self.at + 1), Some(Token::Sign("(")));
        if let (Some(Token::Word(f, false)), true) = (self.peek().cloned(), function) {
            if f != "count" { return Err(format!("{}() is not there yet", f.to_uppercase())) }
            self.at += 2;
            if !(self.sign("*") && self.sign(")")) { return Err("only COUNT(*) is there yet".into()) }
            return Ok(What::Count);
        }
        // It could be a column's name, but then no other name follows it.
        if self.is("distinct") && matches!(self.t.get(self.at + 1), Some(Token::Word(w, q)) if *q || w != "from") { return Err(self.odd("")) }
        self.list(|p| p.name("a column")).map(What::Columns)
    }
    fn condition(&mut self) -> Res<Condition> {
        if self.sign("(") { return Err("parentheses are not there yet".into()) }
        let column = self.name("a column")?;
        if self.word("is") {
            let not = self.word("not");
            self.need("null")?;
            return Ok(Condition { column, test: Test::Null(!not) });
        }
        const OPS: [(&str, Op); 7] = [("=", Op::Eq), ("<>", Op::Ne), ("!=", Op::Ne), ("<", Op::Lt), (">", Op::Gt), ("<=", Op::Le), (">=", Op::Ge)];
        let op = OPS.iter().find(|o| self.sign(o.0)).ok_or_else(|| self.odd("a comparison"))?.1;
        Ok(Condition { column, test: Test::Compare(op, self.literal()?) })
    }
    fn literal(&mut self) -> Res<Literal> {
        let sign = if self.sign("-") { "-" } else { self.sign("+"); "" };
        let l = match self.peek() {
            Some(Token::Number(n)) => Literal::Number(format!("{sign}{n}")),
            Some(Token::Text(t)) if sign.is_empty() => Literal::Text(t.clone()),
            Some(Token::Word(w, false)) if w == "null" => return Err("nothing is equal to NULL; write IS NULL or IS NOT NULL".into()),
            Some(Token::Word(..)) => return Err("a column can only be compared with a value yet, and text goes in single quotes".into()),
            _ => return Err(self.odd("a value")),
        };
        self.at += 1;
        Ok(l)
    }
}
