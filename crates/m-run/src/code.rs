//! What the interpreter runs: the syntax tree with names, functions and special variables resolved, multiple arguments split
//! into single commands, and short forms for what programs do most.

use m_parse::{BinOp, LockKind, LockOp, Sym};
use m_value::pattern::Pattern;
use m_value::Val;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The commands of a line, of a FOR body or of an indirect argument list.
pub type Code = Rc<[K]>;

#[derive(Debug)]
pub struct Rtn {
    pub name: Sym,
    pub lines: Vec<Line>,
    pub labels: HashMap<Sym, usize>,
    pub src: Vec<Vec<u8>>,
}
#[derive(Debug)]
pub struct Line {
    pub label: Option<Sym>,
    pub formals: Option<Box<[Sym]>>,
    pub level: u16,
    pub code: Code,
}

#[derive(Debug)]
pub enum K {
    /// Postcondition: when false, skip so many commands.
    Unless(Ex, u32),
    Raise(m_value::Code),
    /// After the text of $ETRAP: `QUIT:$QUIT "" QUIT`.
    TrapQuit,
    /// Direct mode: read a line and run it, again and again.
    Prompt,
    /// After the text of $ZTRAP: run the line again.
    AgainLine,
    SetL(Sym, Ex),
    SetL1(Sym, Box<(Ex, Ex)>),
    /// One of these SETs that puts something behind what the variable holds, like `S X=X_Y`.
    Append(Box<K>),
    Set(Box<SetIr>),
    If(Box<[IfArg]>),
    IfTest,
    Else,
    For(Rc<ForIr>),
    Quit,
    QuitV(Ex),
    DoBlock,
    Do(Box<CallIr>),
    Goto(Box<Entry>),
    Xecute(Ex),
    /// `D @X` and the like: X's text is a list of arguments for the command of that name.
    ArgInd(&'static str, Ex),
    Write(Io),
    Read(Box<ReadIr>),
    NewAll,
    NewExcept(Box<[NameArg]>),
    New(Sym),
    NewSv(Sv),
    KillAll,
    KillExcept(Box<[NameArg]>),
    Kill(VRef),
    KillNode(VRef),
    Merge(Box<(VRef, VRef)>),
    /// No names: release everything.
    LockAll(LockKind),
    Lock(LockKind, Box<LockIr>),
    Hang(Ex),
    Halt,
    Break(Box<[Ex]>),
    Open(Box<DevIr>),
    Use(Box<DevIr>),
    Close(Box<DevIr>),
    Job(Box<JobIr>),
    View(Box<[Box<[Ex]>]>),
    TStart(Box<TsIr>),
    TCommit,
    TRestart,
    TRollback(Option<Ex>),
    ZGoto(Box<(Option<Ex>, Option<Entry>)>),
    ZWrite(Box<[ZwrIr]>),
    /// Any other Z command, with one argument (a list of colon-separated parts) or none.
    Z(&'static str, Box<[Fa]>),
}

#[derive(Debug)]
pub enum IfArg { E(Ex), Ind(Ex) }

#[derive(Debug)]
pub struct SetIr { pub to: Box<[Tgt]>, pub from: Ex }
#[derive(Debug)]
pub enum Tgt {
    Var(VRef),
    Piece { v: VRef, delim: Ex, from: Option<Ex>, to: Option<Ex>, z: bool },
    Extract { v: VRef, from: Option<Ex>, to: Option<Ex>, z: bool },
    Sv(Sv),
    /// `S (@X,Y)=1`
    Ind(Ex),
}

#[derive(Debug)]
pub struct ForIr { pub var: Option<VRef>, pub args: Box<[ForArg]>, pub body: Code }
#[derive(Debug)]
pub enum ForArg { Once(Ex), Step { from: Ex, by: Ex, to: Option<Ex> } }

#[derive(Debug, Default)]
pub struct Entry {
    pub label: NameIr,
    pub off: Option<Ex>,
    pub rtn: NameIr,
    /// Written in a routine, not in text compiled at run time: a missing label gives another error.
    pub fixed: bool,
}
#[derive(Debug, Default)]
pub enum NameIr { #[default] None, Name(Sym), Ind(Ex) }
#[derive(Debug)]
pub enum NameArg { Name(Sym), Ind(Ex) }

#[derive(Debug)]
pub struct CallIr {
    pub to: Entry,
    pub args: Option<Box<[Act]>>,
    /// Some argument has a side effect, so plain local variables among the arguments are read last, as YottaDB does.
    pub late: bool,
    /// Written out in a routine line, with a label of that routine: YottaDB counts the arguments before it goes there.
    pub near: bool,
    /// Where a fixed target was found last time, good while the job's link generation is the same.
    pub memo: RefCell<Option<(u32, Rc<Rtn>, usize)>>,
}
#[derive(Debug)]
pub enum Act {
    Omit,
    Ref(Sym),
    /// `.@X`: X's text is the name.
    RefInd(Ex),
    Val(Ex),
}

#[derive(Debug)]
pub struct JobIr { pub call: CallIr, pub params: Box<[ParIr]>, pub timeout: Option<Ex> }
#[derive(Debug)]
pub struct ParIr { pub key: Option<Vec<u8>>, pub val: Option<Ex> }
#[derive(Debug)]
pub struct DevIr { pub dev: Ex, pub params: Box<[ParIr]>, pub timeout: Option<Ex>, pub mnemonic: Option<Ex> }
#[derive(Debug)]
pub struct LockIr { pub op: LockOp, pub names: Box<[VRef]>, pub timeout: Option<Ex> }
#[derive(Debug)]
pub struct TsIr { pub restart: TsVars, pub params: Box<[ParIr]> }
#[derive(Debug)]
pub enum TsVars { NoRestart, All, Names(Box<[NameArg]>) }

#[derive(Debug)]
pub enum Io { Line, Page, Tab(Ex), Char(Ex), Control(Vec<u8>, Box<[Ex]>), Text(Ex),
    /// A concatenation with slots for what comes early, see order.rs.
    Parts(usize, Box<[Ex]>),
}
#[derive(Debug)]
pub struct ReadIr { pub v: VRef, pub star: bool, pub count: Option<Ex>, pub timeout: Option<Ex> }
#[derive(Debug)]
pub enum ZwrIr { All, Var(VRef), Pattern(Vec<u8>), Ind(Ex) }

#[derive(Debug)]
pub enum VRef {
    L(Sym, Box<[Ex]>),
    G(GRef),
    Ss(&'static str, Box<[Ex]>),
    Ind(Box<IndRef>),
    /// A global reference that was made early, see order.rs.
    Slot(usize),
}
#[derive(Debug)]
pub enum GRef { Full { name: Rc<[u8]>, subs: Box<[Ex]>, env: Box<[Ex]> }, Naked(Box<[Ex]>) }
#[derive(Debug)]
pub struct IndRef {
    pub name: Ex,
    pub subs: Option<Box<[Ex]>>,
    /// The text seen last time and what it meant.
    pub memo: RefCell<Option<(Rc<[u8]>, Rc<VRef>)>>,
}

#[derive(Debug)]
pub enum Ex {
    Lit(Val),
    L(Sym),
    L1(Sym, Box<Ex>),
    LN(Sym, Box<[Ex]>),
    G(Box<GRef>),
    Ss(&'static str, Box<[Ex]>),
    Ind(Box<IndRef>),
    Sv(Sv),
    Fn(F, Box<[Fa]>),
    /// Some argument is a local variable that a later one may change, and is read after it.
    FnLate(F, Box<[Fa]>),
    Cat(Box<[Ex]>),
    /// Local variables are read after the rest.
    CatLate(Box<[Ex]>),
    Bin(BinOp, Box<(Ex, Ex)>),
    /// The left side is a local variable that the right one may change: it is read last.
    BinLate(BinOp, Box<(Ex, Ex)>),
    /// In a list of subscripts: a local variable that is read after the rest of the list, which may change it.
    Late(Box<Ex>),
    /// AND and OR stop early. `touch`: the right side has global references, which still move the naked indicator.
    /// `early` is evaluated right after the left side.
    Logic { and: bool, not: bool, touch: bool, early: Box<[crate::order::Early]>, ab: Box<(Ex, Ex)> },
    /// An expression with so many early parts, a part's value, and the global node at such a reference. See order.rs.
    Scope(usize, Box<Ex>),
    Slot(usize),
    GSlot(usize),
    /// Afterwards the last reference is what it was behind this slot.
    Back(usize, Box<Ex>),
    /// Has no effects. After an error the second form, in YottaDB's order, is run: it may give another error. See order.rs.
    Retry(Box<(Ex, Ex)>),
    Plus(Box<Ex>),
    Minus(Box<Ex>),
    Not(Box<Ex>),
    Match(Box<(Ex, PatIr)>, bool),
    Select(Box<[(Ex, Ex)]>),
    Text(Box<Entry>),
    Extrinsic(Box<CallIr>),
    /// `@x@(1,2)` as what DO calls: the text of x with the values behind it.
    Called(Box<(Ex, Box<[Ex]>)>),
    External(Vec<u8>),
    /// Such as a function that does not exist: an error only when it is evaluated.
    Raise(m_value::Code),
}
#[derive(Debug)]
pub enum PatIr {
    Fixed(Pattern),
    /// With a code that means nothing, which may be an error when it runs.
    Odd(Pattern),
    Ind(Ex),
}
/// Argument of a function.
#[derive(Debug)]
pub enum Fa { Omit, E(Ex), V(VRef) }

macro_rules! names {
    ($(#[$m:meta])* $e:ident: $($v:ident $n:literal),* $(,)?) => {
        $(#[$m])* #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum $e { $($v),* }
        impl $e {
            pub fn by_name(n: &str) -> Option<$e> { match n { $($n => Some($e::$v),)* _ => None } }
        }
    };
}
names! { /// Intrinsic functions.
    F: Ascii "ASCII", Char "CHAR", Data "DATA", Extract "EXTRACT", Find "FIND", Fnumber "FNUMBER", Get "GET",
    Increment "INCREMENT", Justify "JUSTIFY", Length "LENGTH", Name "NAME", Next "NEXT", Order "ORDER", Piece "PIECE",
    Qlength "QLENGTH", Qsubscript "QSUBSCRIPT", Query "QUERY", Random "RANDOM", Reverse "REVERSE", Stack "STACK",
    Translate "TRANSLATE", View "VIEW", ZAscii "ZASCII", ZAhandle "ZAHANDLE", ZAtransform "ZATRANSFORM", ZBitand "ZBITAND",
    ZBitcount "ZBITCOUNT", ZBitfind "ZBITFIND", ZBitget "ZBITGET", ZBitlen "ZBITLEN", ZBitnot "ZBITNOT", ZBitor "ZBITOR",
    ZBitset "ZBITSET", ZBitstr "ZBITSTR", ZBitxor "ZBITXOR", ZChar "ZCHAR", ZConvert "ZCONVERT", ZCollate "ZCOLLATE",
    ZDate "ZDATE", ZData "ZDATA", ZExtract "ZEXTRACT", ZFind "ZFIND", ZGetjpi "ZGETJPI", ZIncrement "ZINCREMENT",
    ZJustify "ZJUSTIFY", ZJobexam "ZJOBEXAM", ZLength "ZLENGTH", ZMessage "ZMESSAGE", ZPrevious "ZPREVIOUS", ZParse "ZPARSE",
    ZPiece "ZPIECE", ZQgblmod "ZQGBLMOD", ZSearch "ZSEARCH", ZSigproc "ZSIGPROC", ZSocket "ZSOCKET", ZSubstr "ZSUBSTR",
    ZSyslog "ZSYSLOG", ZTranslate "ZTRANSLATE", ZTrnlnm "ZTRNLNM", ZWidth "ZWIDTH", ZWrite "ZWRITE",
}
names! { /// Special variables.
    Sv: Device "DEVICE", Ecode "ECODE", Estack "ESTACK", Etrap "ETRAP", Horolog "HOROLOG", Io "IO", Job "JOB", Key "KEY",
    Principal "PRINCIPAL", Quit "QUIT", Reference "REFERENCE", Stack "STACK", Storage "STORAGE", System "SYSTEM", Test "TEST",
    Tlevel "TLEVEL", Trestart "TRESTART", X "X", Y "Y", ZA "ZA", ZB "ZB", ZAllocstor "ZALLOCSTOR", ZAudit "ZAUDIT",
    ZCstatus "ZCSTATUS", ZChset "ZCHSET", ZClose "ZCLOSE", ZCmdline "ZCMDLINE", ZCompile "ZCOMPILE", ZDirectory "ZDIRECTORY",
    ZDateform "ZDATEFORM", ZError "ZERROR", ZEditor "ZEDITOR", ZEof "ZEOF", ZGbldir "ZGBLDIR", ZHorolog "ZHOROLOG", ZIo "ZIO",
    ZIcuver "ZICUVER", ZIninterrupt "ZININTERRUPT", ZInterrupt "ZINTERRUPT", ZJob "ZJOB", ZKey "ZKEY", ZLevel "ZLEVEL",
    ZMalloclim "ZMALLOCLIM", ZMaxtptime "ZMAXTPTIME", ZMlkhash "ZMLKHASH", ZMode "ZMODE", ZOnlnrlbk "ZONLNRLBK",
    ZPosition "ZPOSITION", ZPatnumeric "ZPATNUMERIC", ZPin "ZPIN", ZPout "ZPOUT", ZPrompt "ZPROMPT", ZQuit "ZQUIT",
    ZRealstor "ZREALSTOR", ZReldate "ZRELDATE", ZRoutines "ZROUTINES", ZStatus "ZSTATUS", ZSource "ZSOURCE", ZStep "ZSTEP",
    ZStrpllim "ZSTRPLLIM", ZSystem "ZSYSTEM", ZTrap "ZTRAP", ZTcode "ZTCODE", ZTdata "ZTDATA", ZTdelim "ZTDELIM",
    ZTexit "ZTEXIT", ZTimeout "ZTIMEOUT", ZTlevel "ZTLEVEL", ZTname "ZTNAME", ZToldval "ZTOLDVAL", ZTriggerop "ZTRIGGEROP",
    ZTslate "ZTSLATE", ZTupdate "ZTUPDATE", ZTvalue "ZTVALUE", ZTwormhole "ZTWORMHOLE", ZUsedstor "ZUSEDSTOR", ZUt "ZUT",
    ZVersion "ZVERSION", ZYerror "ZYERROR", ZYintrsig "ZYINTRSIG", ZYjobparent "ZYJOBPARENT", ZYrelease "ZYRELEASE",
    ZYsqlnull "ZYSQLNULL",
}
