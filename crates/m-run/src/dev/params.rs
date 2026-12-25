//! Device parameters: names, abbreviations and which command takes them. Found by asking YottaDB about every prefix of
//! every keyword of its manual.

use super::codes::{DEVPARINAP, DEVPARPARSE, DEVPARUNK, DEVPARVALREQ};
use super::Param;
use m_value::{MErr, Res, Val};

/// Flags: the parameter may be used with OPEN, USE or CLOSE; it needs a value.
pub const O: u8 = 1;
pub const U: u8 = 2;
pub const C: u8 = 4;
const V: u8 = 8;

/// Full name, length of the shortest abbreviation, flags. Where an abbreviation fits several, the first wins. Names of VMS and
/// tape days are accepted and ignored, as YottaDB does.
const TABLE: &[(&str, usize, u8)] = &[
    ("ALLOCATION", 4, O | V), ("APPEND", 2, O), ("ATTACH", 2, O | U | V), ("BLOCKSIZE", 2, O | V), ("CENABLE", 2, U),
    ("CHSET", 3, O | U | V), ("CLEARSCREEN", 3, U), ("COMMAND", 4, O | V), ("CONNECT", 4, O | U | V), ("CONTIGUOUS", 4, O),
    ("CONVERT", 4, U), ("CTRAP", 2, U | V), ("DELETE", 4, C), ("DELIMITER", 4, O | U | V), ("DESTROY", 4, C), ("DETACH", 3, U | V),
    ("DOWNSCROLL", 3, U), ("EBCDIC", 2, O | U), ("ECHO", 2, U), ("EDITING", 2, U), ("EMPTERM", 4, O | U), ("ERASELINE", 6, U),
    ("ESCAPE", 2, U), ("EXCEPTION", 3, O | U | C | V), ("EXTENTSIZE", 3, O | V), ("EXTENDED", 3, O | V), ("EXTGAP", 3, O | V),
    ("FILTER", 1, U | V), ("FFLF", 2, O | U), ("FIFO", 3, O), ("FIXED", 3, O), ("FLUSH", 3, U), ("FOLLOW", 3, O | U),
    ("GROUP", 1, O | C | V), ("HOSTSYNC", 3, U), ("HUPENABLE", 2, U), ("ICHSET", 6, O | U | V), ("IKEY", 4, O | U | V),
    ("INCREMENT", 2, U), ("INDEPENDENT", 3, O), ("INREWIND", 3, O | U), ("INSERT", 3, U), ("INSEEK", 5, O | U | V),
    ("IOERROR", 3, O | U | V), ("KEY", 3, O | U | V), ("LABEL", 3, O | U | V), ("LENGTH", 2, U | V), ("LISTEN", 2, O | U | V),
    ("MOREREADTIME", 1, O | U | V), ("NEWVERSION", 3, O), ("NOCENABLE", 4, U), ("NOCONVERT", 6, U), ("NODELIMITER", 6, O | U),
    ("NODESTROY", 6, C), ("NOEBCDIC", 4, O | U), ("NOECHO", 4, U), ("NOEDITING", 4, U), ("NOEMPTERM", 6, O | U), ("NOESCAPE", 4, U),
    ("NOFFLF", 6, O | U), ("NOFILTER", 5, U), ("NOFIXED", 5, O), ("NOFOLLOW", 5, O | U), ("NOHOSTSYNC", 5, U), ("NOHUPENABLE", 4, U),
    ("NOINSERT", 4, U), ("NOPASTHRU", 4, U), ("NOREADONLY", 6, O), ("NOREADSYNC", 7, U), ("NOSEEK", 4, O), ("NOSTREAM", 4, O),
    ("NOSTDERR", 5, O), ("NOTERMINATOR", 4, U), ("NOTIMEOUT", 4, C), ("NOTRUNCATE", 5, O | U), ("NOTTSYNC", 4, U),
    ("NOTYPEAHEAD", 4, U), ("NOWAIT", 4, U), ("NOWRAP", 4, O | U), ("NOWRITEONLY", 7, O), ("OWNER", 1, O | C | V),
    ("OCHSET", 6, O | U | V), ("OKEY", 4, O | U | V), ("OPTIONS", 7, O | U | V), ("OUTREWIND", 9, O | U), ("OUTSEEK", 7, O | U | V),
    ("OVERWRITE", 9, U), ("PAD", 3, O | V), ("PARSE", 4, O), ("PASTHRU", 4, U), ("PROT", 3, O | C | V), ("RCHK", 4, O | U),
    ("READONLY", 4, O), ("READSYNC", 5, U), ("RECORDSIZE", 3, O | V), ("RENAME", 3, C | V), ("REPLACE", 3, C | V),
    ("REWIND", 3, O | U | C), ("RFA", 3, U), ("RFM", 3, O | V), ("SYSTEM", 1, O | C | V), ("SEEK", 2, O | U | V), ("SHARE", 2, O),
    ("SHELL", 3, O | V), ("SOCKET", 2, O | U | C | V), ("SPACE", 3, U | C | V), ("SPOOL", 3, C), ("STREAM", 2, O), ("STDERR", 3, O | V),
    ("SUBMIT", 2, O), ("TERMINATOR", 2, U | V), ("TIMEOUT", 3, C | V), ("TRUNCATE", 3, O | U), ("TTSYNC", 4, U), ("TYPEAHEAD", 4, U),
    ("UIC", 2, O | C | V), ("UPSCROLL", 2, U), ("URGENT", 2, U), ("USER", 2, C | V), ("VARIABLE", 2, O), ("WORLD", 1, O | C | V),
    ("WAIT", 2, U), ("WIDTH", 2, U | V), ("WRAP", 2, O | U), ("WRITEONLY", 5, O), ("WRITELB", 6, U | V), ("WRITEOF", 7, U | C),
    ("WRITETM", 6, U | C), ("X", 1, U | V), ("Y", 1, U | V), ("ZBFSIZE", 7, O | U | V), ("ZDELAY", 2, O | U), ("ZFF", 3, O | U | V),
    ("ZIBFSIZE", 2, O | U | V), ("ZLENGTH", 4, U | V), ("ZLISTEN", 4, O | U | V), ("ZNODELAY", 8, O | U), ("ZNOFF", 5, O | U),
    ("ZNOFILTER", 9, U), ("ZNOWRAP", 7, O | U), ("ZWIDTH", 4, U | V),
    ("ZWRAP", 4, O | U),
];

/// One parameter with its full name. `val` is empty for those that take none.
#[derive(Clone, Debug)]
pub struct Par {
    pub key: &'static str,
    pub val: Val,
}

impl Par {
    pub fn bytes(&self) -> Vec<u8> { self.val.bytes().into_owned() }
    pub fn int(&self) -> Res<i64> { self.val.int() }
}

fn find(key: &[u8]) -> Option<(&'static str, u8)> {
    TABLE.iter().find(|(n, min, _)| key.len() >= *min && n.as_bytes().starts_with(key)).map(|t| (t.0, t.2))
}

/// Checks the list for one command (`O`, `U` or `C`) and expands the names.
pub fn resolve(ps: &[Param], cmd: u8) -> Res<Vec<Par>> {
    let mut out = Vec::with_capacity(ps.len());
    for p in ps {
        let Some(key) = &p.key else {
            // A lone empty expression stands for "no parameters"; YottaDB has no positional ones.
            if p.val.as_ref().is_none_or(|v| v.is_empty()) { continue }
            return Err(MErr::new(DEVPARPARSE));
        };
        let (key, f) = find(&key.to_ascii_uppercase()).ok_or(MErr::new(DEVPARUNK))?;
        if f & cmd == 0 { return Err(MErr::new(DEVPARINAP)) }
        if f & V != 0 && p.val.is_none() { return Err(MErr::new(DEVPARVALREQ)) }
        // With a Z in front these mean the same.
        let key = match key { "ZNOFILTER" | "ZNOWRAP" | "ZWRAP" | "ZWIDTH" | "ZLENGTH" => &key[1..], k => k };
        out.push(Par { key, val: p.val.clone().unwrap_or_else(Val::empty) });
    }
    Ok(out)
}
