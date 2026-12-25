//! Which names YottaDB knows, with their abbreviations. The table was made by asking YottaDB about every prefix of every
//! name and all one to three letter combinations (tests/tools/names.py), not from a list.

use std::collections::HashMap;
use std::sync::OnceLock;

/// How the arguments of an intrinsic function look.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Sig {
    /// Values: at least, at most. Where one is missing YottaDB says COMMA.
    V(u8, u8),
    /// The same, but a missing one is EXPR.
    E(u8, u8),
    /// Values, and those after the first may be left out, but not at the end.
    Gap(u8, u8),
    /// Values, and those after the first may be left out anywhere.
    Loose(u8, u8),
    /// A variable by name, then up to so many values.
    Var(u8),
    /// $INCREMENT: like Var(1), with its own error.
    Incr,
    Next, Handle, Global, Select, Text, Socket, Convert,
}
use Sig::*;

/// Full name, shortest abbreviation from which every longer prefix also works (0: only the full name), arguments.
/// The first entry that fits an abbreviation wins.
const FNS: &[(&str, usize, Sig)] = &[
    ("ASCII", 0, V(1, 2)), ("CHAR", 0, V(1, 255)), ("DATA", 0, Var(0)), ("EXTRACT", 0, V(1, 3)), ("FIND", 0, V(2, 3)),
    ("FNUMBER", 0, V(2, 3)), ("GET", 0, Var(1)), ("INCREMENT", 0, Incr), ("JUSTIFY", 0, V(2, 3)), ("LENGTH", 0, V(1, 2)),
    ("NAME", 0, Var(1)), ("NEXT", 0, Next), ("ORDER", 0, Var(1)), ("PIECE", 0, V(2, 4)), ("QLENGTH", 0, V(1, 1)),
    ("QSUBSCRIPT", 0, E(2, 2)), ("QUERY", 0, Var(1)), ("RANDOM", 0, V(1, 1)), ("REVERSE", 0, V(1, 1)), ("SELECT", 0, Select),
    ("STACK", 0, V(1, 2)), ("TEXT", 0, Text), ("TRANSLATE", 0, V(1, 3)), ("VIEW", 0, V(1, 255)),
    ("ZASCII", 2, V(1, 2)), ("ZAHANDLE", 3, Handle), ("ZATRANSFORM", 3, E(2, 4)), ("ZAUDITLOG", 3, V(1, 1)),
    ("ZBITAND", 5, V(2, 2)), ("ZBITCOUNT", 5, V(1, 1)), ("ZBITFIND", 5, V(2, 3)), ("ZBITGET", 5, V(2, 2)),
    ("ZBITLEN", 5, V(1, 1)), ("ZBITNOT", 5, V(1, 1)), ("ZBITOR", 5, V(2, 2)), ("ZBITSET", 5, V(3, 3)),
    ("ZBITSTR", 6, V(1, 2)), ("ZBITXOR", 5, V(2, 2)), ("ZCHAR", 2, V(1, 255)), ("ZCONVERT", 3, Convert),
    ("ZCOLLATE", 4, E(2, 3)), ("ZDATE", 2, V(1, 4)), ("ZDATA", 4, Var(0)), ("ZEXTRACT", 2, V(1, 3)), ("ZFIND", 2, V(2, 3)),
    ("ZGETJPI", 2, V(2, 2)), ("ZINCREMENT", 2, Incr), ("ZJUSTIFY", 2, V(2, 3)), ("ZJOBEXAM", 3, V(0, 2)),
    ("ZLENGTH", 2, V(1, 2)), ("ZMESSAGE", 2, V(1, 1)), ("ZPREVIOUS", 2, Var(0)), ("ZPARSE", 3, Gap(1, 5)), ("ZPEEK", 3, V(3, 4)),
    ("ZPIECE", 3, V(2, 4)), ("ZQGBLMOD", 2, Global), ("ZSEARCH", 2, V(1, 2)), ("ZSIGPROC", 3, V(2, 2)),
    ("ZSOCKET", 3, Socket), ("ZSUBSTR", 3, V(1, 3)), ("ZSYSLOG", 3, V(1, 1)), ("ZTRANSLATE", 2, V(1, 3)),
    ("ZTRIGGER", 4, V(1, 3)), ("ZTRNLNM", 4, Loose(1, 6)), ("ZWIDTH", 2, V(1, 1)), ("ZWRITE", 3, V(1, 2)),
    ("ZYCOMPILE", 0, V(1, 1)), ("ZYHASH", 0, V(1, 2)), ("ZYISSQLNULL", 0, V(1, 1)), ("ZYSUFFIX", 0, V(1, 1)),
];
/// Two-letter and other short forms that are not simply a prefix rule.
const FN_SHORT: &[(&str, &str)] = &[("Z", "ZASCII"), ("ZB", "ZBITAND"), ("ZBI", "ZBITAND"), ("ZBIT", "ZBITAND"), 
    ("A", "ASCII"), ("C", "CHAR"), ("D", "DATA"), ("E", "EXTRACT"), ("F", "FIND"), ("FN", "FNUMBER"), ("G", "GET"),
    ("I", "INCREMENT"), ("INCR", "INCREMENT"), ("J", "JUSTIFY"), ("L", "LENGTH"), ("N", "NEXT"), ("NA", "NAME"),
    ("O", "ORDER"), ("P", "PIECE"), ("Q", "QUERY"), ("QL", "QLENGTH"), ("QS", "QSUBSCRIPT"), ("R", "RANDOM"),
    ("RE", "REVERSE"), ("S", "SELECT"), ("ST", "STACK"), ("T", "TEXT"), ("TR", "TRANSLATE"), ("V", "VIEW"),
    ("ZYCO", "ZYCOMPILE"), ("ZYSU", "ZYSUFFIX"),
];

/// What may be done to a special variable besides reading it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Use { Read, Set, New, Both }
use Use::{Both, Read};

const SVS: &[(&str, usize, Use)] = &[
    ("DEVICE", 0, Read), ("ECODE", 0, Use::Set), ("ESTACK", 0, Use::New), ("ETRAP", 0, Both), ("HOROLOG", 0, Read), ("IO", 0, Read),
    ("JOB", 0, Read), ("KEY", 0, Read), ("PRINCIPAL", 0, Read), ("QUIT", 0, Read), ("REFERENCE", 0, Read), ("STACK", 0, Read),
    ("STORAGE", 0, Read), ("SYSTEM", 0, Use::Set), ("TEST", 0, Use::New), ("TLEVEL", 0, Read), ("TRESTART", 0, Read),
    ("X", 0, Use::Set), ("Y", 0, Use::Set),
    ("ZA", 0, Read), ("ZB", 0, Read), ("ZALLOCSTOR", 3, Read), ("ZAUDIT", 3, Read), ("ZCSTATUS", 2, Read), ("ZCHSET", 3, Read),
    ("ZCLOSE", 3, Read), ("ZCMDLINE", 3, Both), ("ZCOMPILE", 3, Use::Set), ("ZDIRECTORY", 2, Use::Set), ("ZDATEFORM", 3, Use::Set),
    ("ZERROR", 2, Use::Set), ("ZEDITOR", 3, Read), ("ZEOF", 3, Read), ("ZGBLDIR", 2, Both), ("ZHOROLOG", 2, Read), ("ZIO", 2, Read),
    ("ZICUVER", 3, Read), ("ZININTERRUPT", 3, Read), ("ZINTERRUPT", 4, Use::Set), ("ZJOB", 2, Read), ("ZKEY", 2, Read),
    ("ZLEVEL", 2, Read), ("ZMALLOCLIM", 2, Use::Set), ("ZMAXTPTIME", 4, Use::Set), ("ZMLKHASH", 3, Read), ("ZMODE", 3, Read),
    ("ZONLNRLBK", 2, Read), ("ZPOSITION", 2, Read), ("ZPATNUMERIC", 3, Read), ("ZPIN", 3, Read), ("ZPOUT", 4, Read),
    ("ZPROMPT", 3, Use::Set), ("ZQUIT", 2, Use::Set), ("ZREALSTOR", 2, Read), ("ZRELDATE", 4, Read), ("ZROUTINES", 3, Use::Set),
    ("ZSTATUS", 2, Use::Set), ("ZSOURCE", 3, Use::Set), ("ZSTEP", 4, Use::Set), ("ZSTRPLLIM", 4, Use::Set), ("ZSYSTEM", 3, Read),
    ("ZTRAP", 2, Both), ("ZTCODE", 3, Read), ("ZTDATA", 3, Read), ("ZTDELIM", 4, Read), ("ZTEXIT", 3, Use::Set),
    ("ZTIMEOUT", 3, Use::Set), ("ZTLEVEL", 3, Read), ("ZTNAME", 3, Read), ("ZTOLDVAL", 3, Read), ("ZTRIGGEROP", 4, Read),
    ("ZTSLATE", 3, Use::Set), ("ZTUPDATE", 3, Read), ("ZTVALUE", 3, Use::Set), ("ZTWORMHOLE", 3, Both), ("ZUSEDSTOR", 2, Read),
    ("ZUT", 0, Read), ("ZVERSION", 2, Read), ("ZYERROR", 0, Both), ("ZYINTRSIG", 0, Read), ("ZYJOBPARENT", 0, Read),
    ("ZYRELEASE", 0, Read), ("ZYSQLNULL", 0, Read),
];
const SV_SHORT: &[(&str, &str)] = &[("Z", "ZA"), ("ZYER", "ZYERROR"), ("ZYERR", "ZYERROR"), 
    ("D", "DEVICE"), ("EC", "ECODE"), ("ES", "ESTACK"), ("ET", "ETRAP"), ("H", "HOROLOG"), ("I", "IO"), ("J", "JOB"), ("K", "KEY"),
    ("P", "PRINCIPAL"), ("Q", "QUIT"), ("R", "REFERENCE"), ("ST", "STACK"), ("S", "STORAGE"), ("SY", "SYSTEM"), ("T", "TEST"),
    ("TL", "TLEVEL"), ("TR", "TRESTART"), ("ZGL", "ZGBLDIR"), ("ZGLD", "ZGBLDIR"), ("ZYJO", "ZYJOBPARENT"), ("ZYRE", "ZYRELEASE"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Word {
    Break, Close, Do, Else, For, Goto, Halt, Hang, H, If, Job, Kill, KillNode, Lock, ZAllocate, ZDeallocate, Merge, New, Open, Quit,
    Read, Set, TCommit, TRestart, TRollback, TStart, Use, View, Write, Xecute,
    ZBreak, ZGoto, ZInvCmd, ZPrint, ZShow, ZStep, ZTrigger, ZWrite, ZMessage,
    /// Z commands without arguments, with a list of values (needed or not), with `value:value` pairs, with `var=var`.
    ZPlain, ZList, ZListOpt, ZPairs, ZMerge,
}

const CMDS: &[(&str, usize, Word)] = &[
    ("BREAK", 1, Word::Break), ("CLOSE", 1, Word::Close), ("DO", 1, Word::Do), ("ELSE", 1, Word::Else), ("FOR", 1, Word::For),
    ("GOTO", 1, Word::Goto), ("HALT", 0, Word::Halt), ("HANG", 0, Word::Hang), ("H", 1, Word::H), ("IF", 1, Word::If), ("JOB", 1, Word::Job),
    ("KILL", 1, Word::Kill), ("LOCK", 1, Word::Lock), ("MERGE", 1, Word::Merge), ("NEW", 1, Word::New), ("OPEN", 1, Word::Open),
    ("QUIT", 1, Word::Quit), ("READ", 1, Word::Read), ("SET", 1, Word::Set), ("TCOMMIT", 2, Word::TCommit), ("TRESTART", 3, Word::TRestart),
    ("TROLLBACK", 3, Word::TRollback), ("TSTART", 2, Word::TStart), ("USE", 1, Word::Use), ("VIEW", 1, Word::View), ("WRITE", 1, Word::Write),
    ("XECUTE", 1, Word::Xecute),
    ("ZALLOCATE", 2, Word::ZAllocate), ("ZATTACH", 3, Word::ZListOpt), ("ZBREAK", 2, Word::ZBreak), ("ZCONTINUE", 2, Word::ZPlain),
    ("ZCOMPILE", 3, Word::ZList), ("ZDEALLOCATE", 2, Word::ZDeallocate), ("ZEDIT", 2, Word::ZPairs), ("ZGOTO", 2, Word::ZGoto),
    ("ZHELP", 2, Word::ZPairs), ("ZHALT", 3, Word::ZListOpt), ("ZINVCMD", 2, Word::ZInvCmd), ("ZKILL", 2, Word::KillNode),
    ("ZLINK", 2, Word::ZPairs), ("ZMESSAGE", 2, Word::ZMessage), ("ZPRINT", 2, Word::ZPrint), ("ZRUPDATE", 2, Word::ZList),
    ("ZSHOW", 2, Word::ZShow), ("ZSTEP", 3, Word::ZStep), ("ZSYSTEM", 3, Word::ZListOpt), ("ZTCOMMIT", 2, Word::ZListOpt),
    ("ZTRIGGER", 3, Word::ZTrigger), ("ZTSTART", 3, Word::ZPlain), ("ZWITHDRAW", 2, Word::KillNode), ("ZWRITE", 3, Word::ZWrite),
    ("ZYDECODE", 0, Word::ZMerge), ("ZYENCODE", 0, Word::ZMerge),
];
const CMD_SHORT: &[(&str, &str)] = &[("Z", "ZALLOCATE"), ("ZYDE", "ZYDECODE"), ("ZYEN", "ZYENCODE")];

/// Every accepted spelling, in upper case.
type Index<T> = HashMap<&'static str, (&'static str, T)>;

fn index<T: Copy>(full: &'static [(&'static str, usize, T)], short: &[(&'static str, &str)]) -> Index<T> {
    let mut m = Index::new();
    for &(n, min, t) in full {
        m.insert(n, (n, t));
        // Outside the Z names only one short form exists, never the lengths between it and the full name.
        let exact = !n.starts_with('Z');
        if min > 0 && min < n.len() {
            for k in min..if exact { min + 1 } else { n.len() } { m.entry(&n[..k]).or_insert((n, t)); }
        }
    }
    for &(s, n) in short { if let Some(&v) = m.get(n) { m.insert(s, v); } }
    m
}

fn find<T: Copy>(m: &Index<T>, name: &[u8]) -> Option<(&'static str, T)> {
    let mut up = [0u8; 16];
    if name.len() > up.len() { return None; }
    for (u, c) in up.iter_mut().zip(name) { *u = c.to_ascii_uppercase(); }
    m.get(std::str::from_utf8(&up[..name.len()]).ok()?).copied()
}

pub(crate) fn function(name: &[u8]) -> Option<(&'static str, Sig)> {
    static M: OnceLock<Index<Sig>> = OnceLock::new();
    find(M.get_or_init(|| index(FNS, FN_SHORT)), name)
}
pub(crate) fn special(name: &[u8]) -> Option<(&'static str, Use)> {
    static M: OnceLock<Index<Use>> = OnceLock::new();
    find(M.get_or_init(|| index(SVS, SV_SHORT)), name)
}
pub(crate) fn command(name: &[u8]) -> Option<(&'static str, Word)> {
    static M: OnceLock<Index<Word>> = OnceLock::new();
    find(M.get_or_init(|| index(CMDS, CMD_SHORT)), name)
}

/// All spellings, for the test against YottaDB's own answers.
#[doc(hidden)]
pub fn all_names() -> [Vec<(&'static str, &'static str)>; 3] {
    fn list<T: Copy>(m: Index<T>) -> Vec<(&'static str, &'static str)> { m.into_iter().map(|(a, (n, _))| (a, n)).collect() }
    [list(index(CMDS, CMD_SHORT)), list(index(FNS, FN_SHORT)), list(index(SVS, SV_SHORT))]
}
