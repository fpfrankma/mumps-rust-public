//! The syntax tree. This file is the contract between the parser and the interpreter: change it only by agreement.

use m_value::pattern::Pattern;
use m_value::{Code, Val};
use std::collections::HashMap;
use std::rc::Rc;

/// A variable, label or routine name, interned per process. Case matters. At most 31 bytes are significant.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Sym(pub u32);

#[derive(Debug)]
pub struct Routine {
    pub name: Sym,
    pub lines: Vec<Line>,
    /// Label to index in `lines`. The first one wins when a label appears twice.
    pub labels: HashMap<Sym, usize>,
    /// The source, for $TEXT.
    pub src: Vec<Vec<u8>>,
}

#[derive(Debug, Default)]
pub struct Line {
    pub label: Option<Sym>,
    /// `Some` when the label has a parameter list, even an empty one.
    pub formals: Option<Vec<Sym>>,
    /// Number of leading periods.
    pub level: u16,
    pub cmds: Rc<[Cmd]>,
}

#[derive(Debug)]
pub struct Cmd {
    /// Byte offset in the line, for error reports.
    pub col: u32,
    pub cond: Option<Expr>,
    pub kind: CmdKind,
}

/// One argument of a command: written out with its own postcondition, or `@expr` standing for a list of arguments.
#[derive(Debug)]
pub enum Arg<T> {
    One { cond: Option<Expr>, v: T },
    Ind(Expr),
}

#[derive(Debug)]
pub enum CmdKind {
    /// Raises this error when reached.
    Error(Code),
    Break(Vec<Expr>),
    Close(Vec<Arg<DevArg>>),
    /// No argument: runs the deeper block that follows.
    DoBlock,
    Do(Vec<Arg<Call>>),
    Else,
    /// Everything after it on the line is its scope and sits in `body`.
    For { var: Option<Lvn>, args: Vec<ForArg>, body: Rc<[Cmd]> },
    /// `F @X=1:1:3`: the control variable is the local one that `@X` names when the FOR begins. Otherwise like `For`.
    ForInd { var: Indir, args: Vec<ForArg>, body: Rc<[Cmd]> },
    Goto(Vec<Arg<EntryRef>>),
    Halt,
    Hang(Vec<Arg<Expr>>),
    /// Empty means "test $TEST".
    If(Vec<Arg<Expr>>),
    Job(Vec<Arg<JobArg>>),
    Kill(Vec<KillArg>),
    /// ZKILL and ZWITHDRAW.
    KillNode(Vec<Arg<Var>>),
    Lock(LockKind, Vec<Arg<LockArg>>),
    Merge(Vec<Arg<(Var, Var)>>),
    New(Vec<NewArg>),
    Open(Vec<Arg<DevArg>>),
    Quit(Option<Expr>),
    Read(Vec<Arg<IoArg>>),
    Set(Vec<Arg<SetArg>>),
    TCommit,
    TRestart,
    TRollback(Option<Expr>),
    TStart { restart: TRestartVars, params: Vec<DevParam> },
    Use(Vec<Arg<DevArg>>),
    /// VIEW keyword and its colon-separated arguments.
    View(Vec<Vec<Expr>>),
    Write(Vec<Arg<IoArg>>),
    Xecute(Vec<Arg<Expr>>),
    /// Any other Z command with its arguments: the full upper-case name, such as "ZWRITE" or "ZSYSTEM".
    Z(&'static str, Vec<Arg<Vec<Option<Expr>>>>),
    ZGoto { level: Option<Expr>, to: Option<EntryRef> },
    ZWrite(Vec<ZwrArg>),
}

#[derive(Debug)]
pub enum ForArg { Once(Expr), Step { from: Expr, by: Expr, to: Option<Expr> } }

/// `label+offset^routine`. Every part may be missing; label and routine may come from indirection.
#[derive(Debug, Default)]
pub struct EntryRef { pub label: Option<NameRef>, pub offset: Option<Expr>, pub routine: Option<NameRef> }

#[derive(Debug)]
pub enum NameRef { Name(Sym), Ind(Box<Expr>) }

#[derive(Debug)]
pub struct Call { pub to: EntryRef, /// `Some` when parentheses are present.
    pub args: Option<Vec<Actual>> }

#[derive(Debug)]
pub enum Actual {
    Omitted, ByRef(Lvn), Value(Expr),
    /// `.@X`. The text must be the name of a local variable without subscripts; YottaDB says INDEXTRACHARS to `A(1)`.
    ByRefInd(Indir),
}

#[derive(Debug)]
pub struct JobArg { pub call: Call, pub params: Vec<DevParam>, pub timeout: Option<Expr> }

#[derive(Debug)]
pub enum KillArg { All, Except(Vec<LocalName>), One { cond: Option<Expr>, v: Var }, Ind(Expr) }

#[derive(Debug)]
pub enum LocalName { Name(Sym), Ind(Expr) }

#[derive(Debug)]
pub enum NewArg { All, Except(Vec<LocalName>), Name(Sym), Special(&'static str), Ind(Expr) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LockKind { Lock, ZAllocate, ZDeallocate }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LockOp { Replace, Plus, Minus }
/// No arguments on the command means "release everything".
#[derive(Debug)]
pub struct LockArg { pub op: LockOp, pub names: Vec<Var>, pub timeout: Option<Expr> }

#[derive(Debug)]
pub enum TRestartVars { NoRestart, None, All, Names(Vec<LocalName>) }

#[derive(Debug)]
pub struct DevArg { pub dev: Expr, pub params: Vec<DevParam>, pub timeout: Option<Expr>, pub mnemonic: Option<Expr> }
/// `KEYWORD` or `KEYWORD=value`, keyword in upper case. A plain expression has no keyword.
#[derive(Debug)]
pub struct DevParam { pub key: Option<Vec<u8>>, pub val: Option<Expr> }

#[derive(Debug)]
pub enum IoArg {
    /// `!`
    NewLine,
    /// `#`
    Page,
    /// `?n`
    Tab(Expr),
    /// `*n` in WRITE
    Char(Expr),
    /// `/name(args)`
    Control(Vec<u8>, Vec<Expr>),
    /// WRITE of a value, or the prompt string of a READ
    Text(Expr),
    /// READ into a variable; `star` for `*v`
    Var { v: Var, star: bool, count: Option<Expr>, timeout: Option<Expr> },
}

#[derive(Debug)]
pub struct SetArg { pub to: Vec<Target>, /// True for `(a,b)=v`.
    pub multi: bool, pub from: Expr }

#[derive(Debug)]
pub enum Target {
    Var(Var),
    Piece { v: Var, delim: Expr, from: Option<Expr>, to: Option<Expr>, /// $ZPIECE works on bytes.
        z: bool },
    Extract { v: Var, from: Option<Expr>, to: Option<Expr>, z: bool },
    Special(&'static str),
    Ind(Expr),
}

#[derive(Debug)]
pub enum ZwrArg { All, Var(Var), /// Name pattern or subscript ranges, kept as source for the interpreter.
    Pattern(Vec<u8>), Ind(Expr) }

#[derive(Debug)]
pub enum Var { L(Lvn), G(Gvn), /// `^$JOB(...)` and the like
    Ssvn(&'static str, Vec<Expr>), Ind(Indir) }

#[derive(Debug)]
pub struct Lvn { pub name: Sym, pub subs: Vec<Expr> }

#[derive(Debug)]
pub enum Gvn {
    Full { name: Sym, subs: Vec<Expr>, /// `^|env|name` or `^[env]name`
        env: Vec<Expr> },
    /// `^(1,2)`: relative to the last global reference.
    Naked(Vec<Expr>),
}

/// `@x` or `@x@(1,2)`
#[derive(Debug)]
pub struct Indir { pub name: Box<Expr>, pub subs: Option<Vec<Expr>> }

#[derive(Debug)]
pub enum Expr {
    Lit(Val),
    Var(Box<Var>),
    /// Special variable by its full upper-case name without `$`, for example "HOROLOG".
    Special(&'static str),
    /// Intrinsic function by its full upper-case name without `$`. Two names are not functions: `` raises an error (see
    /// `raise`), and `(` is a WRITE item that begins with a parenthesis: nothing of it is written before all of it is known.
    Fn(&'static str, Vec<FnArg>),
    /// `$SELECT`
    Select(Vec<(Expr, Expr)>),
    /// `$TEXT`
    Text(Box<EntryRef>),
    /// `$$label^routine(args)`
    Extrinsic(Box<Call>),
    /// `$&package.name(args)`
    External(Vec<u8>, Vec<Actual>),
    Un(UnOp, Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// `x?pattern`; `not` for `'?`
    Match { v: Box<Expr>, pat: PatRef, not: bool },
}

#[derive(Debug)]
pub enum PatRef { Fixed(Pattern), Ind(Box<Expr>) }

/// Functions such as $DATA take a variable, not its value. The parser knows which.
#[derive(Debug)]
pub enum FnArg { Omitted, Value(Expr), Var(Var) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnOp { Plus, Minus, Not }

/// M has no precedence: strictly left to right. The parser builds `a+b*c` as `(a+b)*c`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BinOp {
    Add, Sub, Mul, Div, IntDiv, Mod, Pow, Cat, Eq, Lt, Gt, Follows, Contains, SortsAfter, And, Or, AndIf, OrIf,
    NotEq, NotLt, NotGt, NotFollows, NotContains, NotSortsAfter, NotAnd, NotOr,
}

impl Expr {
    /// An expression that raises `code` when it is evaluated. YottaDB compiles `$ZFOO` or `1E99` into such code, so
    /// `W 5,$ZFOO` writes 5 first and `$S(1:5,1:$ZFOO)` is no error at all. It is a function call without a name.
    pub fn raise(code: Code) -> Expr { Expr::Fn("", vec![FnArg::Value(Expr::Lit(Val::Int(code.num as i64)))]) }
    /// The error, if this expression came from `raise`.
    pub fn raises(&self) -> Option<Code> {
        let Expr::Fn("", a) = self else { return None };
        let [FnArg::Value(Expr::Lit(n))] = a.as_slice() else { return None };
        let n = n.int().ok()?;
        m_value::err::by_num(u32::try_from(n).ok()?)
    }
}
