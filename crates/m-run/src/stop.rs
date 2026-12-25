//! Why running stops before the end of a command.

use m_store::StoreErr;
use m_value::{Code, MErr};

/// An M error, with the text of further messages that YottaDB chains after it in $ZSTATUS.
#[derive(Clone, Debug)]
pub struct Fault { pub e: MErr, pub more: Vec<u8> }

#[derive(Debug)]
pub enum Stop {
    Err(Fault),
    /// The stack was rearranged (ZGOTO); carry on with whatever is on top.
    Cut,
    /// A handler left its level with $ECODE still set: the level now on top must handle the error.
    Propagate,
    /// The transaction must run again from its TSTART.
    Restart,
    /// The level that was on top has ended, and its caller goes on, but not in the middle of an expression.
    Ended,
    /// HALT, with the exit code.
    Exit(i32),
}
pub type R<T> = Result<T, Box<Stop>>;

impl From<MErr> for Box<Stop> {
    #[cold]
    fn from(e: MErr) -> Self { Box::new(Stop::Err(Fault { e, more: vec![] })) }
}
impl From<StoreErr> for Box<Stop> {
    #[cold]
    fn from(e: StoreErr) -> Self {
        match e {
            StoreErr::Restart => Box::new(Stop::Restart),
            StoreErr::Io(t) => {
                let code = Code { name: "DBFILERR", num: 150374570, m: 0, text: "Error with database file {}" };
                MErr::with(code, t).into()
            }
        }
    }
}

#[cold]
pub fn err<T>(c: Code) -> R<T> { Err(MErr::new(c).into()) }

impl Fault {
    #[cold]
    pub fn with(c: Code, arg: impl Into<Vec<u8>>) -> Box<Stop> { MErr::with(c, arg).into() }
    #[cold]
    pub fn args(c: Code, args: impl Into<Vec<Vec<u8>>>) -> Box<Stop> { MErr { code: c, args: args.into() }.into() }
    #[cold]
    pub fn chain(e: MErr, more: &MErr) -> Box<Stop> {
        let mut t = b",".to_vec();
        t.extend(message(more, b'%'));
        Box::new(Stop::Err(Fault { e, more: t }))
    }
}

/// `%YDB-E-NAME, text`. Errors of the operating system are called ENO and their number.
pub fn message(e: &MErr, lead: u8) -> Vec<u8> {
    let mut o = vec![lead];
    let whose = if e.code.name.starts_with("ENO") { "SYSTEM" } else { "YDB" };
    o.extend(format!("{whose}-E-{}, ", e.code.name).bytes());
    let mut args = e.args.iter();
    let mut parts = e.code.text.split("{}");
    o.extend(parts.next().unwrap_or("").bytes());
    for p in parts {
        o.extend(args.next().map_or(&b""[..], |a| a));
        o.extend(p.bytes());
    }
    o
}
