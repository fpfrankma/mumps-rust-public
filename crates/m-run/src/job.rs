//! One M job: its variables, its stack, and the loop that runs commands.
//!
//! The M stack is data (`frames`), not Rust recursion, so GOTO, ZGOTO, error traps and transaction restarts only rearrange
//! vectors. Rust recursion happens for extrinsic functions alone: `go` runs until the function's frame is gone.
//!
//! Inside a frame, `acts` is what is being executed: the line, then possibly a FOR body or an indirect argument list on top.

use crate::code::*;
use crate::codes;
use crate::dev::Devices;
use crate::engine::{Engine, Halt};
use crate::session::Session;
use crate::stop::{err, Fault, Stop, R};
use crate::trap::Lev;
use crate::vars::{Cell, Vars};
use m_parse::Sym;
use m_store::Store;
use m_value::Val;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;

/// So many levels raise STACKCRIT; a tenth more, for a handler to run in, STACKOFLOW.
const MAX_FRAMES: usize = 8000;
/// Indirect argument lists inside each other.
const MAX_NEST: usize = 1000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Run, Do, Block, Ext, Xec, Direct }

#[derive(Clone)]
pub struct Frame {
    pub kind: Kind,
    /// None while an XECUTE string runs.
    pub rtn: Option<Rc<Rtn>>,
    pub line: usize,
    /// Leading periods of the lines this frame runs.
    pub level: u16,
    /// Lengths of `acts` and `saves` when the frame began.
    pub acts: usize,
    pub saves: usize,
    /// $TEST to put back, for blocks and extrinsics.
    pub test: Option<bool>,
    /// What XECUTE got.
    pub text: Option<Rc<[u8]>>,
    /// The text of $ETRAP or $ZTRAP itself runs in this frame.
    pub in_trap: bool,
    /// Direct mode is at work in this frame: at least one of its `acts` is a prompt.
    pub prompted: bool,
    /// TSTARTs done in this frame and not yet closed.
    pub tstarts: u32,
    /// How many of them there were when the trap started here.
    pub before_trap: u32,
    /// An error from further in has started the trap here while it was at work already. A function may then end without
    /// a value. This is odd behavior, but our aim is to do what YottaDB does.
    pub again: bool,
}

#[derive(Clone)]
pub struct Act { pub code: Code, pub pc: usize, pub lp: Option<Box<Loop>> }

/// A running FOR.
#[derive(Clone)]
pub struct Loop {
    ir: Rc<ForIr>,
    arg: usize,
    var: Option<(Sym, Vec<Val>)>,
    step: Val,
    /// None: no limit, or a list element that has run.
    limit: Option<Val>,
    once: bool,
}

/// What a frame's end puts back.
#[derive(Clone)]
pub enum Save {
    Var(Sym, Option<Rc<Cell>>),
    /// Exclusive NEW: the names it left alone and all others with their cells.
    Others(Rc<(Vec<Sym>, Vec<(Sym, Rc<Cell>)>, Vec<Rc<Cell>>)>),
    Etrap(Rc<[u8]>, Rc<[u8]>),
    Estack(usize),
    Test(bool),
    Zyerror(Rc<[u8]>),
    Zgbldir(Vec<u8>),
}

/// A lock of this job. LOCK counts; ZALLOCATE does not, and neither releases the other's hold.
#[derive(Clone)]
pub struct Held { pub name: m_store::lock::LockName, pub count: u32, pub z: bool }

/// The last global reference.
pub type Naked = crate::refs::GLoc;

#[derive(Default)]
pub struct Fx(u64);
impl Hasher for Fx {
    fn write(&mut self, b: &[u8]) {
        for c in b.chunks(8) {
            let mut w = [0u8; 8];
            w[..c.len()].copy_from_slice(c);
            self.write_u64(u64::from_le_bytes(w));
        }
    }
    fn write_u64(&mut self, v: u64) { self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95) }
    fn write_u32(&mut self, v: u32) { self.write_u64(v as u64) }
    fn write_usize(&mut self, v: usize) { self.write_u64(v as u64) }
    fn write_u8(&mut self, v: u8) { self.write_u64(v as u64) }
    fn finish(&self) -> u64 { self.0 }
}
pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

pub struct Job {
    pub eng: Arc<Engine>,
    pub ses: Arc<Session>,
    /// How others make this job end.
    pub halt: Arc<Halt>,
    pub store: Arc<dyn Store>,
    /// $JOB
    pub id: u32,
    pub dev: Devices,
    pub vars: Vars,
    pub frames: Vec<Frame>,
    pub acts: Vec<Act>,
    pub saves: Vec<Save>,
    pub test: bool,
    /// What the last QUIT with an argument returned.
    pub ret: Option<Val>,
    pub naked: Option<Naked>,

    pub rtns: FxMap<Sym, Rc<Rtn>>,
    /// Goes up when a routine is replaced, so remembered call targets are looked up again.
    pub links: u32,
    pub texts: FxMap<Rc<[u8]>, Code>,
    pub refs: FxMap<Rc<[u8]>, Rc<VRef>>,
    pub lists: FxMap<(&'static str, Rc<[u8]>), Code>,

    pub ecode: Vec<u8>,
    pub etrap: Rc<[u8]>,
    pub ztrap: Rc<[u8]>,
    pub zstatus: Vec<u8>,
    /// Number of the last error.
    pub error: u32,
    pub zerror: Rc<[u8]>,
    pub zyerror: Rc<[u8]>,
    /// The frame whose $ETRAP is handling the current error.
    pub trap_at: Option<usize>,
    /// What $STACK() tells about the last error.
    pub levs: Vec<Lev>,
    /// If $ZTRAP was to handle the first of the errors in $ECODE, $STACK() tells nothing about levels begun after it. This is
    /// odd behavior, but our aim is to do what YottaDB does.
    pub levs_shut: bool,
    /// $STACK when $ESTACK was last NEWed.
    pub estack: usize,
    pub stack_crit: bool,

    pub tp: Option<crate::tran::Tp>,
    /// $TRESTART
    pub tries: u32,
    pub sv: crate::svn::Settings,
    pub locks: Vec<Held>,
    /// Locks got and timed out, for ZSHOW.
    pub lock_stats: (u64, u64),
    pub rng: u64,
}

impl Job {
    pub fn new(eng: Arc<Engine>, ses: Arc<Session>, id: u32, dev: Devices, halt: Arc<Halt>) -> Job {
        let sv = crate::svn::Settings::new(&ses);
        Job {
            store: eng.store.clone(), id, dev, vars: Vars::default(), frames: vec![], acts: vec![], saves: vec![], test: true,
            ret: None, naked: None, rtns: FxMap::default(), links: 0, texts: FxMap::default(),
            refs: FxMap::default(), lists: FxMap::default(), ecode: vec![], etrap: Rc::from(ses.etrap.as_slice()),
            ztrap: Rc::from(if ses.etrap.is_empty() { &b"B"[..] } else { b"" }),
            zstatus: vec![], error: 0, zerror: Rc::from(&b"Unprocessed $ZERROR, see $ZSTATUS"[..]), zyerror: Rc::from(&b""[..]), trap_at: None,
            levs: vec![], levs_shut: false, estack: 0, stack_crit: false, tp: None, tries: 0, sv, locks: vec![], lock_stats: (0, 0), rng: crate::time::seed(id), eng, ses, halt,
        }
    }

    pub fn top(&mut self) -> &mut Frame { self.frames.last_mut().expect("a running job has a frame") }
    /// $STACK
    pub fn level(&self) -> usize { self.frames.len().saturating_sub(1) }

    // ---- frames ----

    pub fn push(&mut self, kind: Kind, rtn: Option<Rc<Rtn>>, line: usize, level: u16) -> R<()> {
        if self.frames.len() >= MAX_FRAMES {
            if self.frames.len() >= MAX_FRAMES + MAX_FRAMES / 10 { return err(codes::STACKOFLOW) }
            if !self.stack_crit {
                self.stack_crit = true;
                return err(codes::STACKCRIT);
            }
        }
        let test = matches!(kind, Kind::Block | Kind::Ext).then_some(self.test);
        self.frames.push(Frame {
            kind, rtn, line, level, acts: self.acts.len(), saves: self.saves.len(), test, text: None, in_trap: false, prompted: false, tstarts: 0, before_trap: 0, again: false,
        });
        Ok(())
    }

    /// Takes the top frame off: NEWed variables come back, $TEST too.
    pub fn pop(&mut self) {
        let Some(f) = self.frames.pop() else { return };
        self.acts.truncate(f.acts);
        self.unsave(f.saves);
        if let Some(t) = f.test { self.test = t }
        if self.trap_at.is_some_and(|t| t >= self.frames.len()) { self.trap_at = None }
        if self.frames.len() < MAX_FRAMES / 2 { self.stack_crit = false }
        self.give_up(f.tstarts);
    }
    pub fn unsave(&mut self, down_to: usize) {
        while self.saves.len() > down_to {
            match self.saves.pop().expect("longer than down_to") {
                Save::Var(s, c) => { self.vars.bind(s, c); }
                Save::Others(o) => {
                    let gone: Vec<Sym> = self.vars.live().iter().copied().filter(|s| !o.0.contains(s)).collect();
                    for s in gone { self.vars.bind(s, None); }
                    for (s, c) in &o.1 { self.vars.bind(*s, Some(c.clone())); }
                }
                Save::Etrap(e, z) => (self.etrap, self.ztrap) = (e, z),
                Save::Estack(n) => self.estack = n,
                Save::Test(t) => self.test = t,
                Save::Zyerror(z) => self.zyerror = z,
                Save::Zgbldir(d) => self.sv.zgbldir = d,
            }
        }
    }

    /// QUIT from the top frame.
    pub fn leave(&mut self, val: Option<Val>) -> R<()> {
        let f = self.top();
        let ext = f.kind == Kind::Ext;
        if f.tstarts > 0 { return err(codes::TPQUIT) }
        if val.is_some() && !ext {
            // Noticed late: the level is still there, but its NEWs have been undone. This is odd behavior, but our aim is to
            // do what YottaDB does.
            let (saves, test) = (f.saves, f.test);
            self.unsave(saves);
            if let Some(t) = test { self.test = t }
            return err(codes::NOTEXTRINSIC);
        }
        let missing = ext && val.is_none() && !f.again;
        self.ret = val;
        let handled = self.trap_at == Some(self.frames.len() - 1);
        self.pop();
        if handled && !self.ecode.is_empty() { return Err(Box::new(Stop::Propagate)) }
        if missing { return err(codes::QUITARGREQD) }
        Ok(())
    }

    // ---- the loop ----

    /// Runs until only `base` frames are left.
    pub fn go(&mut self, base: usize) -> R<()> {
        loop {
            match self.burst(base) {
                Ok(()) => return Ok(()),
                Err(stop) => {
                    self.recover(stop, base)?;
                    if self.frames.len() == base { return Ok(()) }
                }
            }
        }
    }

    fn burst(&mut self, base: usize) -> R<()> {
        'act: loop {
            let f = self.frames.last().expect("base is below the top");
            if self.acts.len() == f.acts {
                if f.kind == Kind::Direct && f.rtn.is_none() { return Ok(()) }
                if !self.next_line()? {
                    self.leave(None)?;
                    if self.frames.len() == base { return Ok(()) }
                }
                continue;
            }
            let a = self.acts.last().expect("checked above");
            let (code, mut pc) = (a.code.clone(), a.pc);
            loop {
                let Some(k) = code.get(pc) else {
                    if self.dev.interrupt.load(Relaxed) && self.acts.last().is_some_and(|a| a.lp.is_some()) {
                        self.save_pc(pc);
                        self.interrupted()?;
                        continue 'act;
                    }
                    if self.next_round()? { pc = 0; continue }
                    self.acts.pop();
                    continue 'act;
                };
                pc += 1;
                match k {
                    K::SetL(s, e) => {
                        let v = self.ex(e)?;
                        self.vars.make(*s).borrow_mut().val = Some(v);
                    }
                    K::SetL1(s, ab) => self.set_one(*s, ab)?,
                    K::Append(k) => self.append(k)?,
                    K::Unless(c, n) => if !self.truth(c)? { pc += *n as usize },
                    K::If(a) => {
                        self.test = self.if_args(a)?;
                        if !self.test { pc = code.len() }
                    }
                    K::IfTest => if !self.test { pc = code.len() },
                    K::Else => if self.test { pc = code.len() },
                    // From here on commands may change the stack, so the place to come back to is stored first.
                    K::For(ir) => {
                        self.save_pc(pc);
                        self.start_for(ir)?;
                        continue 'act;
                    }
                    K::Quit => {
                        let floor = self.floor();
                        if let Some(i) = self.acts[floor..].iter().rposition(|a| a.lp.is_some()) {
                            self.acts.truncate(floor + i);
                            continue 'act;
                        }
                        if self.quit_prompt() { continue 'act }
                        self.leave(None)?;
                        if self.frames.len() == base { return Ok(()) }
                        continue 'act;
                    }
                    K::QuitV(e) => {
                        let floor = self.floor();
                        if self.acts[floor..].iter().any(|a| a.lp.is_some()) { return err(codes::QUITARGUSE) }
                        // `leave` refuses the value when nobody wants it, after evaluating it as YottaDB does.
                        let v = self.ex(e)?;
                        self.leave_prompt();
                        self.leave(Some(v))?;
                        if self.frames.len() == base { return Ok(()) }
                        continue 'act;
                    }
                    K::TrapQuit => {
                        self.end_level()?;
                        if self.frames.len() == base { return Ok(()) }
                        continue 'act;
                    }
                    K::AgainLine => { self.again_line(); continue 'act }
                    K::Do(c) => { self.save_pc(pc); self.call(c, Kind::Do)?; continue 'act }
                    K::DoBlock => {
                        self.save_pc(pc);
                        let f = self.frames.last().expect("running");
                        let (r, line, level) = (f.rtn.clone(), f.line, f.level + 1);
                        self.push(Kind::Block, r, line, level)?;
                        continue 'act;
                    }
                    K::Goto(e) => {
                        self.goto(e)?;
                        // `A G A` never comes to a next line.
                        if self.dev.interrupt.load(Relaxed) { self.interrupted()? }
                        continue 'act;
                    }
                    K::Xecute(e) => {
                        let v = self.ex(e)?;
                        let text = crate::eval::text_rc(&v);
                        let code = self.compile(&text)?;
                        self.save_pc(pc);
                        self.push(Kind::Xec, None, 0, 0)?;
                        self.top().text = Some(text);
                        self.acts.push(Act { code, pc: 0, lp: None });
                        continue 'act;
                    }
                    K::ArgInd(name, e) => {
                        let v = self.ex(e)?;
                        let code = self.arg_list(name, &v)?;
                        if code.is_empty() { continue }
                        // `S X="@X" W @X` never ends.
                        if self.acts.len() - self.frames.last().expect("running").acts > MAX_NEST { return err(codes::STACKCRIT) }
                        self.save_pc(pc);
                        self.acts.push(Act { code, pc: 0, lp: None });
                        continue 'act;
                    }
                    K::Prompt => { self.prompt()?; continue 'act }
                    // After Ctrl-C and ZCONTINUE the READ starts again.
                    K::Read(r) => { self.save_pc(pc - 1); self.read(r)? }
                    K::ZGoto(z) => { self.save_pc(pc); self.zgoto(z)?; continue 'act }
                    K::TStart(t) => { self.save_pc(pc - 1); self.tstart(t)?; }
                    K::Break(a) => {
                        self.save_pc(pc);
                        self.do_break(a)?;
                        continue 'act;
                    }
                    K::Z(name, a) => { self.save_pc(pc); self.zcommand(name, a)? }
                    other => self.simple(other)?,
                }
            }
        }
    }

    fn save_pc(&mut self, pc: usize) { self.acts.last_mut().expect("running").pc = pc }

    /// Goes to the next line of the frame's own level. False at the end of the routine or block.
    fn next_line(&mut self) -> R<bool> {
        if self.dev.interrupt.load(Relaxed) { self.interrupted()?; return Ok(true) }
        let f = self.frames.last_mut().expect("running");
        let Some(r) = &f.rtn else { return Ok(false) };
        loop {
            let i = f.line + 1;
            let Some(l) = r.lines.get(i) else { return Ok(false) };
            if l.level < f.level { return Ok(false) }
            // The error belongs to the line before. If that is a line of a deeper block, it never runs at this level.
            if l.level == f.level && l.formals.is_some() {
                return if i > 0 && r.lines[i - 1].level > f.level { Ok(false) } else { err(codes::FALLINTOFLST) };
            }
            f.line = i;
            if l.level > f.level { continue }
            if l.code.is_empty() { continue }
            let code = l.code.clone();
            self.acts.push(Act { code, pc: 0, lp: None });
            return Ok(true);
        }
    }

    /// Puts the frame on a line and starts it. A line deeper than the frame's level is passed over.
    pub fn start_line(&mut self, rtn: Rc<Rtn>, line: usize) {
        let l = &rtn.lines[line];
        let code = l.code.clone();
        let f = self.frames.last_mut().expect("running");
        f.level = f.level.min(l.level);
        let skip = l.level > f.level;
        f.line = line;
        f.rtn = Some(rtn);
        if !skip { self.acts.push(Act { code, pc: 0, lp: None }) }
    }

    /// Text of XECUTE and of traps.
    pub fn compile(&mut self, text: &Rc<[u8]>) -> R<Code> {
        if let Some(c) = self.texts.get(text) { return Ok(c.clone()) }
        let code = crate::lower::commands(&*m_parse::parse_commands(text)?);
        // Text that is wrong somewhere does not run at all, and the error belongs to the level that wanted to run it.
        if let Some(c) = wrong(&code) { return err(c) }
        if self.texts.len() > 20_000 { self.texts.clear() }
        self.texts.insert(text.clone(), code.clone());
        Ok(code)
    }
    /// An indirect argument list of command `name`.
    pub fn arg_list(&mut self, name: &'static str, v: &Val) -> R<Code> {
        let text = crate::eval::text_rc(v);
        if text.is_empty() { return Ok(Rc::new([])) }
        let k = (name, text);
        if let Some(c) = self.lists.get(&k) { return Ok(c.clone()) }
        let code = crate::lower::command(&m_parse::parse_args(name, &k.1)?);
        if self.lists.len() > 20_000 { self.lists.clear() }
        self.lists.insert(k, code.clone());
        Ok(code)
    }

    fn if_args(&mut self, a: &[IfArg]) -> R<bool> {
        for a in a {
            let ok = match a {
                IfArg::E(e) => self.truth(e)?,
                IfArg::Ind(e) => {
                    let v = self.ex(e)?;
                    let code = self.arg_list("IF", &v)?;
                    match code.first() {
                        Some(K::If(a)) => self.if_args(a)?,
                        Some(K::Raise(c)) => return err(*c),
                        _ => self.test,
                    }
                }
            };
            // Each argument sets $TEST, and the next one may ask for it.
            self.test = ok;
            if !ok { return Ok(false) }
        }
        Ok(true)
    }

    // ---- FOR ----

    fn start_for(&mut self, ir: &Rc<ForIr>) -> R<()> {
        let var = match &ir.var {
            None => None,
            Some(v) => match self.loc(v)? {
                crate::refs::Loc::L(s, subs) => Some((s, subs)),
                _ => return err(codes::VAREXPECTED),
            },
        };
        let mut lp = Box::new(Loop { ir: ir.clone(), arg: 0, var, step: Val::Int(0), limit: None, once: true });
        if ir.var.is_none() || self.next_arg(&mut lp)? {
            self.acts.push(Act { code: ir.body.clone(), pc: 0, lp: Some(lp) });
        }
        Ok(())
    }

    /// Starts the next argument of FOR. False when there is none left.
    fn next_arg(&mut self, lp: &mut Loop) -> R<bool> {
        let ir = lp.ir.clone();
        while let Some(a) = ir.args.get(lp.arg) {
            lp.arg += 1;
            let (s, subs) = lp.var.as_ref().expect("arguments need a variable");
            let s = *s;
            match a {
                ForArg::Once(e) => {
                    let v = self.ex(e)?;
                    (lp.once, lp.limit) = (true, None);
                    self.vars.make(s).borrow_mut().make(subs).val = Some(v);
                    return Ok(true);
                }
                ForArg::Step { from, by, to } => {
                    let from = crate::eval::plus(&self.ex(from)?)?;
                    lp.step = crate::eval::plus(&self.ex(by)?)?;
                    lp.limit = match to { Some(t) => Some(crate::eval::plus(&self.ex(t)?)?), None => None };
                    lp.once = false;
                    let runs = !past(&from, &lp.step, &lp.limit)?;
                    self.vars.make(s).borrow_mut().make(subs).val = Some(from);
                    if runs { return Ok(true) }
                }
            }
        }
        Ok(false)
    }

    /// The end of a code sequence: if it is a FOR body, does it run again?
    fn next_round(&mut self) -> R<bool> {
        let Some(mut lp) = self.acts.last_mut().and_then(|a| a.lp.take()) else { return Ok(false) };
        let more = self.advance(&mut lp)?;
        self.acts.last_mut().expect("running").lp = Some(lp);
        Ok(more)
    }
    fn advance(&mut self, lp: &mut Loop) -> R<bool> {
        let Some((s, subs)) = &lp.var else { return Ok(true) };
        if lp.once { return self.next_arg(lp) }
        let s = *s;
        if subs.is_empty() {
            if let (Some(c), Val::Int(step)) = (self.vars.get(s), &lp.step) {
                let mut n = c.borrow_mut();
                if let Some(Val::Int(i)) = &mut n.val {
                    let next = *i + *step;
                    let small = next.unsigned_abs() < crate::eval::SMALL;
                    match &lp.limit {
                        Some(Val::Int(l)) if small => {
                            if if *step < 0 { next < *l } else { next > *l } { drop(n); return self.next_arg(lp) }
                            *i = next;
                            return Ok(true);
                        }
                        None if small => { *i = next; return Ok(true) }
                        _ => {}
                    }
                }
            }
        }
        let now = self.vars.get(s).and_then(|c| c.borrow().at(subs).and_then(|n| n.val.clone()));
        let Some(now) = now else { return Err(self.undef_local(s, subs)) };
        let next = crate::eval::add(&now, &lp.step)?;
        if past(&next, &lp.step, &lp.limit)? { return self.next_arg(lp) }
        let subs = subs.clone();
        self.vars.make(s).borrow_mut().make(&subs).val = Some(next);
        Ok(true)
    }

    // ---- calls ----

    /// DO of a label, and the start of an extrinsic function.
    pub fn call(&mut self, c: &CallIr, kind: Kind) -> R<()> {
        let known = c.memo.borrow().as_ref().filter(|m| m.0 == self.links).map(|m| (m.1.clone(), m.2));
        let (rtn, line) = match known {
            Some(k) => k,
            None => {
                // `$$@X` holds a label only, `D @X` a whole entry reference.
                let found = if kind == Kind::Ext { self.find_plain(&c.to, false) } else { self.find_entry(&c.to) };
                let found = match found { Ok(f) => f, Err(e) => return self.no_entry(c, e) };
                let fixed = matches!((&c.to.label, &c.to.rtn, &c.to.off), (NameIr::None | NameIr::Name(_), NameIr::Name(_), None));
                if fixed { *c.memo.borrow_mut() = Some((self.links, found.0.clone(), found.1)) }
                found
            }
        };
        match &c.args {
            // An extrinsic function has a list, even if it is not written.
            None if kind != Kind::Ext && rtn.lines[line].formals.is_none() => {
                self.push(kind, None, 0, 0)?;
                self.start_line(rtn, line);
            }
            // Without a list the parameters exist all the same, undefined.
            None => self.enter(kind, rtn, line, vec![])?,
            Some(a) => {
                let given = match self.actuals(a, c.late) {
                    // A variable that is passed as it is, is looked at last.
                    Err(e) if !c.near && rtn.lines[line].formals.is_none() && passes(a, &e) => return Err(Fault::with(codes::FMLLSTMISSING, "")),
                    given => given?,
                };
                if c.near { too_many(&rtn, line, &given)? }
                self.enter(kind, rtn, line, given)?;
            }
        }
        Ok(())
    }
    /// The arguments are evaluated before anybody looks for the label; variables passed as they are only if the label
    /// should have been in the same routine.
    #[cold]
    fn no_entry(&mut self, c: &CallIr, e: Box<Stop>) -> R<()> {
        for a in c.args.iter().flat_map(|a| a.iter()) { if let Act_::Val(x) = a { if c.near || !matches!(x, Ex::L(_)) { self.ex(x)?; } } }
        Err(e)
    }
    /// Pushes a frame with parameters bound.
    pub fn enter(&mut self, kind: Kind, rtn: Rc<Rtn>, line: usize, given: Vec<Given>) -> R<()> {
        let l = &rtn.lines[line];
        let Some(formals) = &l.formals else { return Err(Fault::with(codes::FMLLSTMISSING, "")) };
        self.push(kind, None, 0, 0)?;
        if let Err(e) = too_many(&rtn, line, &given) {
            self.start_line(rtn, line);
            return Err(e);
        }
        let mut given = given.into_iter();
        for s in formals.iter() {
            let cell = match given.next() {
                Some(Given::Cell(c)) => Some(c),
                Some(Given::Val(v)) => {
                    let c = Rc::<Cell>::default();
                    c.borrow_mut().val = Some(v);
                    Some(c)
                }
                _ => None,
            };
            let old = self.vars.bind(*s, cell);
            self.saves.push(Save::Var(*s, old));
        }
        self.start_line(rtn, line);
        Ok(())
    }
    pub fn actuals(&mut self, a: &[Act_], late: bool) -> R<Vec<Given>> {
        let mut out = Vec::with_capacity(a.len());
        if !late {
            for (i, x) in a.iter().enumerate() {
                out.push(match x {
                    Act_::Omit => Given::Omit,
                    Act_::Ref(s) => Given::Cell(self.vars.make(*s).clone()),
                    Act_::RefInd(e) => self.ref_ind(e)?,
                    Act_::Val(e) => match self.ex(e) {
                        Ok(v) => Given::Val(v),
                        Err(x) => {
                            let rest = a[i + 1..].iter().filter_map(|a| match a { Act_::Val(e) if !matches!(e, Ex::L(_)) => Some(e), _ => None });
                            if matches!(e, Ex::L(_)) { for e in rest { self.ex(e)?; } }
                            return Err(x);
                        }
                    },
                });
            }
            return Ok(out);
        }
        let mut held = Vec::with_capacity(a.len());
        for x in a {
            held.push(match x {
                Act_::Val(e) => Ok(self.hold(e)?),
                Act_::Ref(s) => Err(Given::Cell(self.vars.make(*s).clone())),
                Act_::RefInd(e) => Err(self.ref_ind(e)?),
                Act_::Omit => Err(Given::Omit),
            });
        }
        for h in held { out.push(match h { Ok(h) => Given::Val(self.held(h)?), Err(g) => g }) }
        Ok(out)
    }
    /// `.@X`: the text must be a name without subscripts, or another indirection.
    fn ref_ind(&mut self, e: &Ex) -> R<Given> {
        let mut v = self.ex(e)?;
        for _ in 0..500 {
            let t = crate::eval::text_rc(&v);
            if let Some(rest) = t.strip_prefix(b"@") {
                let e = crate::lower::expr(&m_parse::parse_expr(rest)?);
                v = self.ex(&e)?;
                continue;
            }
            let n = t.iter().enumerate().take_while(|(i, c)| c.is_ascii_alphabetic() || (*i == 0 && **c == b'%') || (*i > 0 && c.is_ascii_digit())).count();
            if n == 0 { return err(codes::VAREXPECTED) }
            if n < t.len() { return err(codes::INDEXTRACHARS) }
            return Ok(Given::Cell(self.vars.make(m_parse::intern(&t)).clone()));
        }
        err(codes::STACKCRIT)
    }

    /// `$$f(...)`: runs the function to its end and returns its value.
    pub fn extrinsic(&mut self, c: &CallIr) -> R<Val> {
        let base = self.frames.len();
        if let Err(e) = self.call(c, Kind::Ext) {
            // The error may have come up inside the function already.
            if self.frames.len() == base { return Err(e) }
            self.recover(e, base)?;
        }
        if self.frames.len() > base { self.go(base)? }
        Ok(self.ret.take().unwrap_or_else(Val::empty))
    }

    fn goto(&mut self, e: &Entry) -> R<()> {
        let (rtn, line) = match self.find_entry(e) {
            Err(x) if matches!(&*x, Stop::Err(f) if f.e.code.num == codes::LABELUNKNOWN.num) => return err(codes::LABELNOTFND),
            r => r?,
        };
        let f = self.top();
        (f.in_trap, f.prompted) = (false, false);
        let acts = f.acts;
        self.acts.truncate(acts);
        self.start_line(rtn, line);
        Ok(())
    }

    /// The nearest frame at or below `i` that runs a routine.
    pub fn routine_frame(&self, i: usize) -> Option<usize> { (0..=i.min(self.frames.len().checked_sub(1)?)).rev().find(|i| self.frames[*i].rtn.is_some()) }
    pub fn current_routine(&self) -> Option<Rc<Rtn>> { self.frames[self.routine_frame(usize::MAX)?].rtn.clone() }

    pub fn name_text(&mut self, n: &NameIr) -> R<Option<Vec<u8>>> {
        Ok(match n {
            NameIr::None => None,
            NameIr::Name(s) => Some(m_parse::sym_bytes(*s).to_vec()),
            NameIr::Ind(e) => Some(self.ex(e)?.bytes().into_owned()),
        })
    }

    /// Where an entry reference leads: routine and line index.
    pub fn find_entry(&mut self, e: &Entry) -> R<(Rc<Rtn>, usize)> {
        // `D @X` as a whole entry reference comes as an indirect label with nothing else.
        if let (NameIr::Ind(x), None, NameIr::None) = (&e.label, &e.off, &e.rtn) {
            let text = self.ex(x)?;
            let e = crate::lower::entry(&m_parse::parse_entryref(&text.bytes())?);
            return self.find_plain(&e, true);
        }
        self.find_plain(e, false)
    }
    /// `ind`: the text came from indirection, which only changes the error for a label that is not there.
    pub fn find_plain(&mut self, e: &Entry, ind: bool) -> R<(Rc<Rtn>, usize)> {
        let label = match &e.label {
            NameIr::None => None,
            NameIr::Name(s) => Some(*s),
            NameIr::Ind(x) => {
                let t = self.ex(x)?;
                Some(m_parse::intern(&t.bytes()))
            }
        };
        let off = match &e.off { Some(x) => self.ex(x)?.int()?, None => 0 };
        let name = match &e.rtn {
            NameIr::None => None,
            NameIr::Name(s) => Some(*s),
            NameIr::Ind(x) => {
                let t = self.ex(x)?;
                Some(m_parse::intern(&t.bytes()))
            }
        };
        let rtn = match name {
            Some(n) => self.routine(n)?,
            None => match self.current_routine() {
                Some(r) => r,
                None => return err(codes::LABELUNKNOWN),
            },
        };
        let start = match label {
            None => 0,
            Some(l) => match rtn.labels.get(&l) {
                Some(i) => *i,
                None if name.is_none() && !ind && e.fixed && matches!(e.label, NameIr::Name(_)) => return err(codes::LABELUNKNOWN),
                None => return Err(Fault::with(codes::LABELMISSING, m_parse::sym_bytes(l))),
            },
        };
        // Without a label the lines are counted from 1, and `+0` is the first one too.
        // One line before the first is the first as well.
        let line = match start as i64 + off { n if label.is_none() && n > 0 => n - 1, -1 if label.is_some() => 0, n => n };
        if line < 0 || line as usize >= rtn.lines.len() {
            let l = label.map_or(&b""[..], m_parse::sym_bytes);
            return Err(Fault::args(codes::OFFSETINV, [l.to_vec(), off.to_string().into_bytes()]));
        }
        Ok((rtn, line as usize))
    }

    // ---- NEW ----

    pub fn new_name(&mut self, s: Sym) {
        let from = self.top().saves;
        let known = self.saves[from..].iter().any(|x| matches!(x, Save::Var(n, _) if *n == s));
        let old = self.vars.bind(s, None);
        if !known { self.saves.push(Save::Var(s, old)) }
    }
    pub fn new_except(&mut self, keep: Vec<Sym>) {
        let gone: Vec<Sym> = self.vars.live().iter().copied().filter(|s| !keep.contains(s)).collect();
        let old = gone.into_iter().filter_map(|s| self.vars.bind(s, None).map(|c| (s, c))).collect();
        // The kept variables count as shared as long as this lasts; ZWRITE shows it.
        let shared = keep.iter().map(|s| self.vars.make(*s).clone()).collect();
        self.saves.push(Save::Others(Rc::new((keep, old, shared))));
    }
}

/// An evaluated parameter.
pub enum Given { Omit, Cell(Rc<Cell>), Val(Val) }
use crate::code::Act as Act_;

/// Is the error about a variable without a value that is an argument as it is?
#[cold]
fn passes(a: &[Act_], why: &Stop) -> bool {
    let Stop::Err(f) = why else { return false };
    f.e.code.num == codes::LVUNDEF.num && a.iter().any(|a| matches!(a, Act_::Val(Ex::L(s)) if f.e.args.first().is_some_and(|n| m_parse::sym_bytes(*s) == &n[..])))
}

/// Has a FOR variable gone past its limit?
fn past(v: &Val, step: &Val, limit: &Option<Val>) -> R<bool> {
    let Some(l) = limit else { return Ok(false) };
    let (v, l) = (v.num()?, l.num()?);
    Ok(if step.num()?.is_neg() { v.cmp(l).is_lt() } else { v.cmp(l).is_gt() })
}

/// The first error in compiled text.
fn wrong(code: &[K]) -> Option<m_value::Code> {
    code.iter().find_map(|k| match k {
        K::Raise(c) => Some(*c),
        K::For(f) if f.body.iter().any(|k| matches!(k, K::QuitV(_))) => Some(codes::QUITARGUSE),
        K::For(f) => wrong(&f.body),
        _ => None,
    })
}

fn too_many(rtn: &Rtn, line: usize, given: &[Given]) -> R<()> {
    match &rtn.lines[line].formals {
        Some(f) if given.len() > f.len() => Err(Fault::with(codes::ACTLSTTOOLONG, "")),
        _ => Ok(()),
    }
}
