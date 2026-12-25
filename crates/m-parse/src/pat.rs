//! The pattern after `?`. m-value reads it; if it is wrong, this finds the place and the error that YottaDB reports.

use crate::scan::*;
use m_value::err::codes::*;
use m_value::pattern::{self, Pattern};

impl P<'_> {
    pub fn pattern(&mut self) -> R<Pattern> {
        match pattern::parse(&self.s[self.i..]) {
            Ok((p, used)) => {
                self.i += used;
                Ok(p)
            }
            Err(e) => {
                self.check_pattern()?;
                self.bad(e.code)
            }
        }
    }

    fn check_pattern(&mut self) -> R<()> {
        if !matches!(self.peek(), b'0'..=b'9' | b'.') { return self.bad(PATCODE) }
        while matches!(self.peek(), b'0'..=b'9' | b'.') {
            let min = self.count();
            if self.eat(b'.') && self.count().is_some_and(|max| max < min.unwrap_or(0)) { return self.bad(PATUPPERLIM) }
            match self.peek() {
                b'"' => if self.quoted().is_none() { return self.bad_at(PATLIT, self.s.len()) },
                b'(' => self.deeper(|p| {
                    p.i += 1;
                    p.check_pattern()?;
                    while p.eat(b',') { p.check_pattern()? }
                    let miss = if p.end() { COMMAORRPAREXP } else { PATCODE };
                    p.need(b')', miss)
                })?,
                _ => {
                    let from = self.i;
                    // YottaDB takes B, D and so on, which mean nothing unless the site defines them
                    while matches!(self.peek().to_ascii_uppercase(), b'A'..=b'X') { self.i += 1 }
                    if self.i == from || self.peek().is_ascii_alphabetic() { return self.bad(PATCLASS) }
                }
            }
        }
        Ok(())
    }
    fn count(&mut self) -> Option<u32> {
        let from = self.i;
        let mut n = 0u32;
        while let c @ b'0'..=b'9' = self.peek() {
            n = n.saturating_mul(10).saturating_add((c - b'0') as u32);
            self.i += 1;
        }
        (self.i > from).then_some(n)
    }
}
