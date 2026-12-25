//! The parameters of OPEN, USE, CLOSE and JOB.
//!
//! YottaDB does not compare a device keyword with whole names. It knows some exact names and otherwise a list of stems,
//! and any keyword that begins with a stem is taken: `NEWFILE` is NEWVERSION. The tables come from asking it about every
//! word of up to four letters and 1,151 longer ones (tests/data/words.txt and long-words.txt).

use crate::ast::*;
use crate::scan::*;
use m_value::err::codes::*;
use m_value::Val;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Verb { Open, Use, Close }

/// Stem, full name, and for OPEN, USE, CLOSE in turn: `v` needs a value, `k` takes none, `n` does not belong there.
const STEMS: &str = "ALLO:ALLOCATION:vnn AP:APPEND:knn AT:ATTACH:vvn BL:BLOCKSIZE:vnn CANO:CANONICAL:kkn CE:CENABLE:nkn CHS:CHSET:vvn \
CLE:CLEARSCREEN:nkn COMM:COMMAND:vnn CONN:CONNECT:vvn CONT:CONTIGUOUS:knn CONV:CONVERT:nkn CT:CTRAP:nvn DELE:DELETE:nnk \
DELI:DELIMITER:vvn DEST:DESTROY:nnk DET:DETACH:nvn DOW:DOWNSCROLL:nkn EB:EBCDIC:kkn EC:ECHO:nkn ED:EDITING:nkn \
EMPT:EMPTERM:kkn ERASEL:ERASELINE:nkn ES:ESCAPE:nkn EXC:EXCEPTION:vvv EXT:EXTENSION:vnn EXTG:EXTGAP:vnn FIE:FIELD:nvn \
FIF:FIFO:knn FIL:FILTER:nvn FIX:FIXED:knn FLA:FLAG:nnk FLU:FLUSH:nkn FOL:FOLLOW:kkn HOL:HOLD:nnk HOS:HOSTSYNC:nkn HU:HUPENABLE:nkn IN:INSERT:nkn \
INDE:INDEPENDENT:knn IOE:IOERROR:vvn LAB:LABEL:vvn LE:LENGTH:nvn LI:LISTEN:vvn LOGF:LOGFILE:nnv LOGQ:LOGQUEUE:nnv LOW:LOWERCASE:nnk \
MORE:MOREREADTIME:vvn NEW:NEWVERSION:knn NOCA:NOCANONICAL:kkn NOCE:NOCENABLE:nkn NOCONV:NOCONVERT:nkn \
NODELI:NODELIMITER:kkn NODEST:NODESTROY:nnk NOEB:NOEBCDIC:kkn NOEC:NOECHO:nkn NOED:NOEDITING:nkn NOEMPT:NOEMPTERM:kkn \
NOES:NOESCAPE:nkn NOFIL:NOFILTER:nkn NOFIX:NOFIXED:knn NOFOL:NOFOLLOW:kkn NOHOS:NOHOSTSYNC:nkn NOHU:NOHUPENABLE:nkn \
NOIN:NOINSERT:nkk NOPAST:NOPASTHRU:nkn NOREADS:NOREADSYNC:nkn NOSE:NOSEEK:knn NOST:NOSTREAM:knn NOTER:NOTERMINATOR:nkn \
NOTI:NOTIMEOUT:nnk NOTRA:NOTRAILING:nnk NOTRU:NOTRUNCATE:kkn NOTT:NOTTSYNC:nkn NOTY:NOTYPEAHEAD:nkn NOWA:NOWAIT:nkn \
NOWRITE:NOWRITEONLY:knn NU:NULL:knn OV:OVERLAY:nkk OW:OWNER:vnv PAG:PAGE:nnk PARS:PARSE:knn PAST:PASTHRU:nkn PRM:PRMMBX:knn \
PRO:PROTECTION:vnv QUE:QUEUE:nnv RCHK:RCHK:kkn READS:READSYNC:nkn REC:RECORDSIZE:vnn REN:RENAME:nnv REP:REPLACE:nnv \
REW:REWIND:kkk SEE:SEEK:vvn SEQ:SEQUENTIAL:knn SHAR:SHARED:knn SHEL:SHELL:vnn SO:SOCKET:vvv SPA:SPACE:nvv SPO:SPOOL:nnk STDE:STDERR:vnn STR:STREAM:knn \
SU:SUBMIT:knn SY:SYSTEM:vnv TE:TERMINATOR:nvn TIM:TIMEOUT:nnv TRU:TRUNCATE:kkn TTSY:TTSYNC:nkn TYPE:TYPEAHEAD:nkn \
UI:UIC:vnv UP:UPSCROLL:nkn UR:URGENT:nkn US:USER:nnv VA:VARIABLE:knn WA:WAIT:nkn WC:WCHECK:kkn WI:WIDTH:nvn WO:WORLD:vnv \
WRITEONLY:WRITEONLY:knn ZD:ZDELAY:kkn ZEX:ZEXCEPTION:vvv ZFIL:ZFILTER:nvn ZI:ZIBFSIZE:vvn ZLIS:ZLISTEN:vvn ZLEN:ZLENGTH:nvn ZWID:ZWIDTH:nvn ZWRA:ZWRAP:kkn";
/// Names that count only as they are, before any stem.
const EXACT: &str = "F:FIELD:nvn FFLF:FFLF:kkn G:GROUP:vnv GROUP:GROUP:vnv ICHSET:ICHSET:vvn IKEY:IKEY:vvn INREWIND:INREWIND:kkn \
INSEEK:INSEEK:vvn KEY:KEY:vvn M:M:knn NOFFLF:NOFFLF:kkn NOFL:NOFLAG:nnk NOPA:NOPAGE:nnk NOREAD:NOREADONLY:knn NOREADONLY:NOREADONLY:knn \
NOTE:NOTE:nnv NOWR:NOWRAP:kkn NOWRAP:NOWRAP:kkn O:OWNER:vnv OCHSET:OCHSET:vvn OKEY:OKEY:vvn OPTIONS:OPTIONS:vvn \
OUTREWIND:OUTREWIND:kkn OUTSEEK:OUTSEEK:vvn READ:READONLY:knn READONLY:READONLY:knn S:SYSTEM:vnv PAD:PAD:vnn RFA:RFA:nkn RFM:RFM:vnn SH:SHARED:knn \
ST:STREAM:knn W:WORLD:vnv WR:WRAP:kkn WRAP:WRAP:kkn WRITE:WRITEONLY:knn WRITELB:WRITELB:nvn WRITEOF:WRITEOF:nkk \
WRITETM:WRITETM:nkk X:X:nvn Y:Y:nvn ZBFSIZE:ZBFSIZE:vvn ZFF:ZFF:vvn \
ZNODELAY:ZNODELAY:kkn ZNOFF:ZNOFF:kkn ZNOFILTER:ZNOFILTER:nkn ZNOWRAP:ZNOWRAP:kkn";

/// JOB's keywords have one short form or are written out; `*` takes any ending. `s`: a string literal, `i`: a number,
/// `-`: no value.
const JOB: &str = "ACC:ACCOUNT:- CMD:CMDLINE:s CMDLINE:CMDLINE:s DEF:DEFAULT:s DEFAULT:DEFAULT:s DET:DETACHED:- \
DETACHED:DETACHED:- ERR:ERROR:s ERROR:ERROR:s GBL:GBLDIR:s GBLDIR:GBLDIR:s IM:IMAGE:s IMAGE:IMAGE:s IN:INPUT:s \
INPUT:INPUT:s LOG:LOGFILE:s LOGFILE:LOGFILE:s NOACC:NOACCOUNT:- NOACCOUN*:NOACCOUNT:- NODET:NODETACHED:- \
NODETACH*:NODETACHED:- NOSWA:NOSWAPPING:- NOSWAPPI*:NOSWAPPING:- OUT:OUTPUT:s OUTPUT:OUTPUT:s PASS:PASSCURLVN:- \
PASSCURLVN:PASSCURLVN:- PRI:PRIORITY:i PRIORITY:PRIORITY:i PRO:PROCESS_NAME:s PROCESS*:PROCESS_NAME:s SCH:SCHEDULE:s \
SCHEDULE:SCHEDULE:s STA:STARTUP:s STARTUP:STARTUP:s SWA:SWAPPING:- SWAPPING:SWAPPING:-";

fn rows(table: &'static str) -> impl Iterator<Item = (&'static str, &'static str, &'static [u8])> {
    table.split(' ').filter_map(|r| {
        let mut p = r.split(':');
        Some((p.next()?, p.next()?, p.next()?.as_bytes()))
    })
}

/// Full name and what the verb does with it, for a keyword in upper case.
fn device_keyword(word: &[u8], verb: Verb) -> Option<(&'static str, u8)> {
    let exact = rows(EXACT).find(|r| r.0.as_bytes() == word);
    let stem = || rows(STEMS).filter(|r| word.starts_with(r.0.as_bytes())).max_by_key(|r| r.0.len());
    let (_, full, uses) = exact.or_else(stem)?;
    Some((full, uses[verb as usize]))
}

/// OWNER, GROUP, WORLD, SYSTEM and UIC take letters out of RWXED. A literal is checked at once.
fn protection_ok(name: &str, v: &Expr) -> bool {
    let Expr::Lit(v) = v else { return true };
    !matches!(name, "OWNER" | "GROUP" | "WORLD" | "SYSTEM") || v.bytes().iter().all(|c| b"RWXED".contains(&c.to_ascii_uppercase()))
}

impl P<'_> {
    /// After the colon.
    pub fn device_params(&mut self, verb: Verb) -> R<Vec<DevParam>> {
        if !self.indirect() { return self.params(|p| p.device_param(verb)) }
        // `@x` holds the whole list
        let v = Var::Ind(self.indirection()?);
        Ok(vec![DevParam { key: None, val: Some(Expr::Var(Box::new(v))) }])
    }
    pub fn job_params(&mut self) -> R<Vec<DevParam>> { self.params(|p| p.job_param()) }

    /// One parameter or several in parentheses.
    fn params(&mut self, mut one: impl FnMut(&mut Self) -> R<DevParam>) -> R<Vec<DevParam>> {
        let several = self.eat(b'(');
        let mut v = vec![one(self)?];
        // Behind an error that waits, YottaDB passes over the rest of the list
        let late = |v: &[DevParam]| v.last().is_some_and(|p| p.val.as_ref().is_some_and(|e| e.raises().is_some()));
        while several && !late(&v) && self.eat(b':') { v.push(one(self)?) }
        if late(&v) { self.skip_params(several)? } else if several { self.need(b')', RPARENMISSING)? }
        Ok(v)
    }
    /// To the parenthesis that closes the list, or to the next blank.
    fn skip_params(&mut self, several: bool) -> R<()> {
        let mut open = several as usize;
        while !self.stop() {
            match self.peek() {
                b'"' => {
                    if self.quoted().is_none() { return self.bad(DEVPARPARSE) }
                    continue;
                }
                c if no_token(c) => return self.bad(DEVPARPARSE),
                b'(' => open += 1,
                b')' if open == 1 && several => {
                    self.i += 1;
                    return Ok(());
                }
                b')' => open = open.saturating_sub(1),
                _ => {}
            }
            self.i += 1;
        }
        Ok(())
    }

    fn device_param(&mut self, verb: Verb) -> R<DevParam> {
        let at = self.i;
        let Some(word) = self.name() else { return self.bad(DEVPARPARSE) };
        let word = word.to_ascii_uppercase();
        let late = match device_keyword(&word, verb) {
            None => DEVPARUNK,
            Some((_, b'n')) => DEVPARINAP,
            Some((full, b'k')) => return Ok(DevParam { key: Some(full.into()), val: None }),
            Some((full, _)) => {
                if self.peek() != b'=' { return Ok(DevParam { key: None, val: Some(self.raise(DEVPARVALREQ, self.i)) }) }
                self.i += 1;
                let v = self.expr(EXPR)?;
                if !protection_ok(full, &v) { return self.bad(DEVPARPROT) }
                return Ok(DevParam { key: Some(full.into()), val: Some(v) });
            }
        };
        Ok(DevParam { key: None, val: Some(self.raise(late, at)) })
    }

    /// JOB takes only literals, and all its complaints come at once.
    fn job_param(&mut self) -> R<DevParam> {
        let at = self.i;
        let word = self.name().unwrap_or(b"").to_ascii_uppercase();
        let fits = |known: &str| match known.strip_suffix('*') {
            Some(stem) => word.starts_with(stem.as_bytes()),
            None => known.as_bytes() == word,
        };
        let Some((_, full, kind)) = rows(JOB).find(|r| fits(r.0)) else { return self.bad_at(JOBPARUNK, at) };
        let key = Some(full.as_bytes().to_vec());
        if kind == b"-" {
            return if self.peek() == b'=' { self.bad(JOBPARNOVAL) } else { Ok(DevParam { key, val: None }) };
        }
        self.need(b'=', JOBPARVALREQ)?;
        let from = self.i;
        let val = if kind == b"s" {
            if self.peek() != b'"' { return self.bad(JOBPARSTR) }
            self.quoted().map(|t| Val::str(&t))
        } else {
            self.eat(b'-');
            while self.peek().is_ascii_digit() { self.i += 1 }
            if !self.s[self.i - 1].is_ascii_digit() || self.peek() == b'.' { return self.bad_at(JOBPARNUM, from) }
            m_value::Num::parse_prefix(&self.s[from..self.i]).ok().map(Val::from)
        };
        let Some(val) = val else { return self.bad(JOBPARVALREQ) };
        Ok(DevParam { key, val: Some(Expr::Lit(val)) })
    }
}
