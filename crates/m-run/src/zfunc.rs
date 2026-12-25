//! The $Z functions that need more than their arguments, and the bit strings.

use crate::code::F;
use crate::codes;
use crate::engine::Why;
use crate::eval::{string, text};
use crate::job::Job;
use crate::stop::{err, Fault, R};
use crate::svn::text_path;
use m_value::{subs, Val};

type Args<'a> = &'a [Option<Val>];
fn arg(a: Args, i: usize) -> Vec<u8> { a.get(i).and_then(Option::as_ref).map_or(vec![], |v| text(v).to_vec()) }
fn upper(a: Args, i: usize) -> Vec<u8> { arg(a, i).to_ascii_uppercase() }
fn int(a: Args, i: usize, d: i64) -> R<i64> { match a.get(i).and_then(Option::as_ref) { Some(v) => Ok(v.int()?), None => Ok(d) } }
fn s(b: impl AsRef<[u8]>) -> R<Val> { string(b.as_ref().to_vec()) }

impl Job {
    pub fn zfunc(&mut self, f: F, a: Args) -> R<Val> {
        match f {
            F::ZDate => zdate(a, self.sv.zdateform),
            F::ZConvert => zconvert(a),
            F::ZWrite => {
                let v = a.first().cloned().flatten().unwrap_or_else(Val::empty);
                if int(a, 1, 0)? != 0 { return Ok(self.unquote(&text(&v)).unwrap_or_else(Val::empty)) }
                let mut o = vec![];
                subs::push_literal(&v, &mut o);
                s(o)
            }
            F::ZMessage => {
                let n = int(a, 0, 0)?;
                match u32::try_from(n).ok().and_then(m_value::err::by_num) {
                    Some(c) => s(format!("%YDB-E-{}, {}", c.name, c.text.replace("{}", "!AD"))),
                    None => s(format!("%SYSTEM-E-UNKNOWN, Unknown error {n}")),
                }
            }
            F::ZTrnlnm => s(self.trnlnm(&arg(a, 0))),
            F::ZParse => { let v: [Vec<u8>; 5] = std::array::from_fn(|i| arg(a, i)); s(self.dev.zparse(v.each_ref().map(|v| &v[..]))?) }
            F::ZSearch => s(self.dev.zsearch(&arg(a, 0), int(a, 1, 0)?)?),
            F::ZGetjpi => self.zgetjpi(int(a, 0, 0)?, &upper(a, 1)),
            F::ZJobexam => self.zjobexam(arg(a, 0)),
            F::ZSigproc => {
                let id = int(a, 0, 0)?;
                let Some(n) = signal(&upper(a, 1)) else { return Ok(Val::Int(22)) };
                let jobs = crate::engine::lock(&self.eng.jobs);
                let Some(j) = u32::try_from(id).ok().and_then(|id| jobs.get(&id)) else { return Ok(Val::Int(3)) };
                match n { 9 => j.halt.end(Why::Gone), 3 | 15 => j.halt.end(Why::Stopped), _ => {} }
                Ok(Val::Int(0))
            }
            F::ZSocket => {
                let n = |i: usize| match a.get(i) { Some(Some(v)) => v.int().map(Some), _ => Ok(None) };
                s(self.dev.zsocket(&arg(a, 0), &upper(a, 1), n(2)?, n(3)?)?)
            }
            F::ZSyslog => Ok(Val::Int(1)),
            F::ZQgblmod | F::ZAhandle => Ok(Val::Int(0)),
            F::ZCollate | F::ZAtransform => {
                // Only the standard order exists, so both ways of asking give the key itself or its value.
                let v = a.first().cloned().flatten().unwrap_or_else(Val::empty);
                if int(a, 2, 0)? != 0 { Ok(subs::decode_one(&text(&v)).0) } else { s(subs::encode(&[v])) }
            }
            F::ZBitstr => {
                let n = int(a, 0, 0)?;
                if !(1..=253_952).contains(&n) { return err(codes::INVBITLEN) }
                let fill = match a.get(1) { Some(Some(v)) => v.truth()?, _ => false };
                Ok(Bits::new(n as usize, |_| fill).val())
            }
            F::ZBitlen => Ok(Val::Int(Bits::of(a, 0)?.len as i64)),
            F::ZBitcount => { let b = Bits::of(a, 0)?; Ok(Val::Int((0..b.len).filter(|i| b.get(*i)).count() as i64)) }
            F::ZBitget => { let b = Bits::of(a, 0)?; let i = b.pos(int(a, 1, 0)?)?; Ok(Val::bool(b.get(i))) }
            F::ZBitset => {
                let b = Bits::of(a, 0)?;
                let i = b.pos(int(a, 1, 0)?)?;
                let on = match a.get(2) { Some(Some(v)) => v.truth()?, _ => false };
                Ok(Bits::new(b.len, |k| if k == i { on } else { b.get(k) }).val())
            }
            F::ZBitfind => {
                let b = Bits::of(a, 0)?;
                let want = match a.get(1) { Some(Some(v)) => v.truth()?, _ => false };
                let from = int(a, 2, 1)?.max(1) as usize - 1;
                Ok(Val::Int((from..b.len).find(|i| b.get(*i) == want).map_or(0, |i| i as i64 + 2)))
            }
            // The unused bits are turned over as well.
            F::ZBitnot => { let mut b = Bits::of(a, 0)?; b.b.iter_mut().for_each(|x| *x = !*x); Ok(b.val()) }
            F::ZBitand | F::ZBitor | F::ZBitxor => {
                let (x, y) = (Bits::of(a, 0)?, Bits::of(a, 1)?);
                let n = if f == F::ZBitor { x.len.max(y.len) } else { x.len.min(y.len) };
                Ok(Bits::new(n, |i| match f { F::ZBitand => x.get(i) && y.get(i), F::ZBitor => x.get(i) || y.get(i), _ => x.get(i) != y.get(i) }).val())
            }
            _ => err(codes::INVFCN),
        }
    }

    /// $ZWRITE(text,1): from the form that ZWRITE shows back to the value. None: not such a form.
    fn unquote(&mut self, t: &[u8]) -> Option<Val> {
        let e = m_parse::parse_expr(t).ok()?;
        fn plain(e: &m_parse::Expr) -> bool {
            use m_parse::{Expr, FnArg};
            match e {
                Expr::Lit(_) => true,
                Expr::Fn("CHAR", a) => a.iter().all(|a| matches!(a, FnArg::Value(e) if plain(e))),
                Expr::Bin(m_parse::BinOp::Cat, a, b) => plain(a) && plain(b),
                Expr::Un(m_parse::UnOp::Minus, e) => plain(e),
                _ => false,
            }
        }
        if !plain(&e) { return None }
        self.ex(&crate::lower::expr(&e)).ok()
    }

    fn trnlnm(&self, name: &[u8]) -> Vec<u8> {
        let n = String::from_utf8_lossy(name);
        if n.is_empty() || n.contains(['=', '\0']) { return vec![] }
        self.dev.env(&n).map_or(vec![], |v| v.to_string_lossy().into_owned().into_bytes())
    }

    fn zgetjpi(&self, pid: i64, what: &[u8]) -> R<Val> {
        let id = if pid == 0 { self.id as i64 } else { pid };
        match what {
            b"ISPROCALIVE" => Ok(Val::bool(u32::try_from(id).is_ok_and(|id| crate::engine::lock(&self.eng.jobs).contains_key(&id)))),
            b"CPUTIM" | b"PRCCPU" | b"STIME" | b"UTIME" | b"CSTIME" | b"CUTIME" => {
                // Hundredths of a second since the job began; the processor's share is not known per thread.
                let t = crate::engine::lock(&self.eng.jobs).get(&(id as u32)).and_then(|j| j.started.elapsed().ok());
                Ok(Val::Int(t.map_or(0, |t| t.as_millis() as i64 / 10)))
            }
            _ => Err(Fault::with(codes::BADJPIPARAM, what)),
        }
    }

    /// $ZJOBEXAM writes everything ZSHOW knows to a file and gives its name.
    fn zjobexam(&mut self, base: Vec<u8>) -> R<Val> {
        self.sv.dumps += 1;
        let base = if base.is_empty() { b"YDB_JOBEXAM".to_vec() } else { base };
        let name = [&base[..], format!(".ZSHOW_DMP_{}_{}", self.id, self.sv.dumps).as_bytes()].concat();
        let all = self.show_all()?;
        let _ = std::fs::write(self.dev.dir.join(text_path(&name)), all.join(&b'\n'));
        s(name)
    }
}

/// The number of a signal, which $ZSIGPROC takes as a number or by name. None: there is none like that.
fn signal(s: &[u8]) -> Option<usize> {
    const NAMES: &str = "HUP INT QUIT ILL TRAP ABRT BUS FPE KILL USR1 SEGV USR2 PIPE ALRM TERM STKFLT CHLD CONT STOP TSTP TTIN TTOU URG XCPU \
        XFSZ VTALRM PROF WINCH IO PWR SYS";
    let name = std::str::from_utf8(s).ok()?;
    if let Ok(n) = name.parse() { return Some(n).filter(|n| *n <= 64) }
    let name = name.strip_prefix("SIG").unwrap_or(name);
    NAMES.split_whitespace().position(|n| n == name).map(|i| i + 1)
}

fn zdate(a: Args, form: i64) -> R<Val> {
    let when = arg(a, 0);
    let mut it = when.split(|c| *c == b',');
    let day = Val::str(it.next().unwrap_or(b"")).int()?;
    let sec = Val::str(it.next().unwrap_or(b"")).int()?;
    if !(-365_000_000..=365_000_000).contains(&day) { return Err(Fault::with(codes::ZDATEBADDATE, day.to_string())) }
    if !(0..86400).contains(&sec) { return Err(Fault::with(codes::ZDATEBADTIME, sec.to_string())) }
    let fmt = match &arg(a, 1)[..] {
        b"" | b"1" if form != 0 && crate::time::civil(day).0 >= 2000 => b"MM/DD/YYYY".to_vec(),
        b"" | b"1" => b"MM/DD/YY".to_vec(),
        b"2" => b"DD-MON-YY".to_vec(),
        f => f.to_vec(),
    };
    match crate::time::zdate(day, sec, &fmt, Some(&arg(a, 2)), Some(&arg(a, 3))) { Some(t) => s(t), None => err(codes::ZDATEFMT) }
}

fn zconvert(a: Args) -> R<Val> {
    let t = arg(a, 0);
    if a.len() < 3 {
        return match &upper(a, 1)[..] {
            b"U" => s(t.to_ascii_uppercase()),
            b"L" => s(t.to_ascii_lowercase()),
            b"T" => {
                let mut start = true;
                s(t.iter().map(|c| {
                    let r = if start { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() };
                    start = c.is_ascii_whitespace();
                    r
                }).collect::<Vec<u8>>())
            }
            _ => Err(Fault::with(codes::BADCASECODE, arg(a, 1))),
        };
    }
    match (&upper(a, 1)[..], &upper(a, 2)[..]) {
        (b"DEC", b"HEX") => {
            let v = Val::str(&t).int()?;
            // Negative numbers keep as few digits as still show the sign.
            let mut h = format!("{v:X}");
            if v < 0 { while h.len() > 1 && h.starts_with("FF") { h.remove(0); } if h.len() > 1 && h.as_bytes()[1] >= b'8' && h.starts_with('F') { h.remove(0); } }
            s(h)
        }
        (b"HEX", b"DEC") => {
            let h = String::from_utf8_lossy(&t).trim_start_matches("0x").trim_start_matches("0X").to_string();
            match u64::from_str_radix(&h, 16) { Ok(v) => Ok(Val::from(v as i64)), Err(_) if h.is_empty() => Ok(Val::Int(0)), Err(_) => err(codes::INVZCONVERT) }
        }
        _ => err(codes::INVZCONVERT),
    }
}

/// A $ZBIT string: the number of unused bits in the last byte, then the bits, highest first.
struct Bits { len: usize, b: Vec<u8> }
impl Bits {
    fn new(len: usize, bit: impl Fn(usize) -> bool) -> Bits {
        let mut b = vec![0u8; len.div_ceil(8)];
        for i in 0..len { if bit(i) { b[i / 8] |= 128 >> (i % 8) } }
        Bits { len, b }
    }
    fn of(a: Args, i: usize) -> R<Bits> {
        let t = arg(a, i);
        match t.split_first() {
            Some((pad @ 0..=7, rest)) if !rest.is_empty() => Ok(Bits { len: rest.len() * 8 - *pad as usize, b: rest.to_vec() }),
            _ => err(codes::INVBITSTR),
        }
    }
    fn get(&self, i: usize) -> bool { i < self.len && self.b[i / 8] & (128 >> (i % 8)) != 0 }
    fn pos(&self, p: i64) -> R<usize> { if p < 1 || p as usize > self.len { err(codes::INVBITPOS) } else { Ok(p as usize - 1) } }
    fn val(self) -> Val {
        let pad = (self.b.len() * 8 - self.len) as u8;
        Val::str(&[&[pad][..], &self.b].concat())
    }
}
