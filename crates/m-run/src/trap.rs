//! Errors: $ECODE, $ZSTATUS, $ETRAP, $ZTRAP, $STACK, ZGOTO.
//!
//! With $ETRAP the handler's text runs in the frame where the error happened, followed by an implicit QUIT. When that frame is
//! left while $ECODE is still set, the frame below handles the same error with its own $ETRAP. A further error while a handler
//! is at work takes the handler's frame away and goes on below it.
//! With $ZTRAP the text runs in the frame of the error and, if it does not go elsewhere, the line starts again.

use crate::code::{Entry, Ex, NameIr, K};
use crate::codes;
use crate::job::{Act, Job, Kind, Save};
use crate::stop::{err, message, Fault, Stop, R};
use m_value::{MErr, Val};
use std::rc::Rc;

/// What $STACK(level,...) says about a level at the time of an error.
#[derive(Clone, Default)]
pub struct Lev { pub how: Vec<u8>, pub place: Vec<u8>, pub mcode: Vec<u8>, pub ecode: Vec<u8> }

impl Job {
    /// Decides how to go on after `stop`. An Err goes on to the `go` further out, whose frames are now on top.
    pub fn recover(&mut self, stop: Box<Stop>, base: usize) -> R<()> {
        let mut stop = stop;
        // Whatever went wrong while the job was told to end, no trap sees it.
        if !matches!(*stop, Stop::Exit(_)) { self.must_end()? }
        loop {
            let mine = self.frames.len() > base;
            let next = match *stop {
                Stop::Exit(_) => return Err(stop),
                Stop::Restart => match self.tp_again() { Ok(true) => Stop::Cut, Ok(false) => Stop::Ended, Err(s) => *s },
                Stop::Ended => {
                    let left = self.frames.len();
                    return if left < base || (left == base && self.trap_text()) { Err(stop) } else { Ok(()) };
                }
                _ if !mine => return Err(stop),
                Stop::Cut => return Ok(()),
                Stop::Err(f) => match self.fault(f) { Ok(()) => return Ok(()), Err(s) => *s },
                Stop::Propagate => match self.trap_from_within() { Ok(()) => return Ok(()), Err(s) => *s },
            };
            stop = Box::new(next);
        }
    }

    fn fault(&mut self, f: Fault) -> R<()> {
        let at = self.frames.len() - 1;
        // A reference with an empty subscript is not kept as the last one.
        if f.e.code.num == codes::NULSUBSC.num { self.naked = None }
        if self.dev.halted() { return Err(Box::new(Stop::Exit(0))) }
        let exception = self.dev.take_exception();
        if exception.is_none() && self.typed_error(&f)? { return Ok(()) }
        if let Some(text) = exception {
            self.record(&f, None);
            return self.device_exception(text);
        }
        // What goes wrong in the trap's text is an error of the trap, but leaving it with an open transaction or with a value that
        // nobody wants, and a TRESTART that is not possible, count as errors of the level: the trap starts again.
        // This is odd behavior, but our aim is to do what YottaDB does.
        let of_level = [codes::TPQUIT.num, codes::NOTEXTRINSIC.num, codes::TRESTNOT.num].contains(&f.e.code.num);
        let in_text = self.frames[at].in_trap && !of_level;
        let active = self.trap_at.filter(|_| !self.ecode.is_empty());
        if in_text {
            let outer = if self.ztrap.is_empty() { codes::ERRWETRAP } else { codes::ERRWZTRAP };
            self.record(&f, Some(outer));
            self.pop_to(at);
            return Err(Box::new(Stop::Propagate));
        }
        self.record(&f, None);
        if f.e.code.num == codes::TRESTNOT.num && self.ztrap.is_empty() { self.past_tstart() }
        if let Some(t) = active {
            self.pop_to(t);
            return Err(Box::new(Stop::Propagate));
        }
        self.run_trap()
    }

    /// A restart that was refused names the line of the TSTART, but with $ETRAP the level stands behind it: on the next
    /// line, if that was the last command.
    fn past_tstart(&mut self) {
        let acts = &self.acts[self.frames.last().map_or(0, |f| f.acts)..];
        let [Act { code, pc, lp: None }] = acts else { return };
        if !matches!(code.get(*pc..), Some([K::TStart(_)])) { return }
        let f = self.top();
        let Some(r) = &f.rtn else { return };
        let level = f.level;
        let next = r.lines.iter().enumerate().skip(f.line + 1).take_while(|(_, l)| l.level >= level && !(l.level == level && l.formals.is_some()))
            .find(|(_, l)| l.level == level && !l.code.is_empty());
        if let Some((i, _)) = next { f.line = i }
    }

    fn pop_to(&mut self, n: usize) { while self.frames.len() > n { self.pop() } }

    /// Notes the error in $ZSTATUS, $ECODE and what $STACK() reports.
    fn record(&mut self, f: &Fault, outer: Option<m_value::Code>) {
        let e = &f.e;
        self.error = e.code.num;
        self.sv.told = false;
        let place = self.place(self.frames.len() - 1);
        let mut z = vec![];
        let first = outer.unwrap_or(e.code);
        z.extend(format!("{},", first.num).bytes());
        z.extend(&place);
        z.push(b',');
        match outer {
            Some(o) => {
                z.extend(message(&MErr::new(o), b'%'));
                z.push(b',');
                z.extend(message(e, b'-'));
            }
            None => z.extend(message(e, b'%')),
        }
        z.extend(&f.more);
        self.zstatus = z;
        let fresh = self.ecode.is_empty();
        // SET $ECODE has put its own codes there already.
        let own = e.code.num == codes::SETECODE.num;
        let mut add = vec![];
        if !own {
            if e.code.m != 0 { add.extend(format!("M{},", e.code.m).bytes()) }
            add.extend(format!("Z{},", e.code.num).bytes());
        }
        if let Some(o) = outer { add.extend(format!("Z{},", o.num).bytes()) }
        if !add.is_empty() {
            if self.ecode.is_empty() { self.ecode.push(b',') }
            self.ecode.extend(&add);
        }
        let top = self.frames.len() - 1;
        if fresh {
            self.levs.clear();
            self.levs_shut = !self.ztrap.is_empty();
        }
        for i in self.levs.len()..=top {
            let l = self.live_level(i);
            self.levs.push(l);
        }
        let mut code = if own { self.ecode.clone() } else { b",".to_vec() };
        code.extend(&add);
        self.levs[top].ecode = code;
    }

    /// The level above has given up on the error, and the top frame is to handle it.
    fn trap_from_within(&mut self) -> R<()> {
        let f = self.top();
        if f.in_trap {
            f.again = true;
            // The text of the first trap is over, and with it the transactions that it began.
            // This is odd behavior, but our aim is to do what YottaDB does.
            let begun = f.tstarts.saturating_sub(f.before_trap);
            self.give_up(begun);
        }
        self.run_trap()
    }

    /// Starts the handler for the current error in the top frame.
    fn run_trap(&mut self) -> R<()> {
        let at = self.frames.len() - 1;
        if self.let_through()? { return Ok(()) }
        let old_style = !self.ztrap.is_empty();
        let text = if old_style { self.ztrap.clone() } else { self.etrap.clone() };
        if text.is_empty() {
            self.pop();
            return Err(Box::new(Stop::Propagate));
        }
        // An error in an XECUTE string: with $ZTRAP it is the line of the routine below that runs again.
        let line_of = self.routine_frame(at);
        self.acts.truncate(self.frames[at].acts);
        let code = match self.compile(&text) {
            Ok(c) => c,
            Err(s) => {
                self.frames[at].in_trap = true;
                return Err(s);
            }
        };
        if old_style {
            if let Some(r) = line_of.filter(|r| *r < at) { self.rewind(r, at) }
        } else {
            self.trap_at = Some(at);
        }
        let f = &mut self.frames[at];
        if !f.in_trap { f.before_trap = f.tstarts }
        f.in_trap = true;
        let after: Rc<[K]> = Rc::new([if old_style { K::AgainLine } else { K::TrapQuit }]);
        self.acts.push(Act { code: after, pc: 0, lp: None });
        self.acts.push(Act { code, pc: 0, lp: None });
        Ok(())
    }

    /// Sets frame `r`, which lies below `top`, back to the start of its line.
    fn rewind(&mut self, r: usize, top: usize) {
        let (from, to) = (self.frames[r].acts, self.frames[r + 1].acts);
        if to <= from { return }
        self.acts.truncate(from + 1);
        let f = &self.frames[r];
        if let Some(rtn) = &f.rtn { self.acts[from] = Act { code: rtn.lines[f.line].code.clone(), pc: 0, lp: None } }
        // A prompt of that frame stays until ZCONTINUE gets there.
        if self.frames[r].prompted { self.acts.push(crate::direct::prompt_act()) }
        let to = self.acts.len();
        for f in &mut self.frames[r + 1..=top] { f.acts = to }
    }

    /// Does the top frame run the text of a trap?
    fn trap_text(&self) -> bool { self.frames.last().is_some_and(|f| f.in_trap && !f.prompted) }
    /// Is that the text of $ETRAP, not of $ZTRAP?
    pub fn ends_after_trap(&mut self) -> bool {
        let from = self.top().acts;
        self.acts.get(from).is_some_and(|a| matches!(a.code.first(), Some(K::TrapQuit)))
    }
    /// The end of the text of $ETRAP is a QUIT, in a function with an empty value.
    ///
    /// If the level was called by the text of another trap, YottaDB does not go on with that text either: what comes after it
    /// is next. A QUIT written in the trap does not do this. This is odd behavior, but our aim is to do what YottaDB does.
    pub fn end_level(&mut self) -> R<()> {
        let f = self.top();
        f.in_trap = false;
        if f.kind == Kind::Direct && f.rtn.is_none() { self.ask_again(); return Ok(()) }
        // A QUIT in the trap's text minds a transaction begun here, the end of the text rolls it back without a word.
        let (open, val) = (f.tstarts, (f.kind == Kind::Ext).then(Val::empty));
        self.give_up(open);
        self.leave(val)?;
        if !self.trap_text() { return Ok(()) }
        let from = self.top().acts;
        self.acts.truncate(from + 1);
        if let Some(a) = self.acts.last_mut() { a.pc = 0 }
        Err(Box::new(Stop::Ended))
    }
    pub fn again_line(&mut self) {
        while self.top().rtn.is_none() && self.frames.len() > 1 { self.pop() }
        let f = self.top();
        (f.in_trap, f.prompted) = (false, false);
        let (acts, line) = (f.acts, f.line);
        match f.rtn.clone() {
            Some(r) => { self.acts.truncate(acts); self.start_line(r, line) }
            None => self.ask_again(),
        }
    }

    /// The EXCEPTION string of a device runs in the frame of the error, like $ZTRAP.
    fn device_exception(&mut self, text: Vec<u8>) -> R<()> {
        let at = self.frames.len() - 1;
        let to = self.floor();
        self.acts.truncate(to);
        let code = self.compile(&Rc::from(text))?;
        if self.frames[at].prompted { self.acts.push(Act { code, pc: 0, lp: None }); return Ok(()) }
        self.acts.push(Act { code: Rc::new([K::AgainLine]), pc: 0, lp: None });
        self.acts.push(Act { code, pc: 0, lp: None });
        Ok(())
    }

    // ---- setting the variables ----

    pub fn set_ecode(&mut self, v: &[u8]) -> R<()> {
        if v.is_empty() {
            self.ecode.clear();
            self.levs.clear();
            self.trap_at = None;
            return Ok(());
        }
        let good = v.len() > 2 && v[0] == b',' && v[v.len() - 1] == b','
            && v[1..v.len() - 1].split(|c| *c == b',').all(|p| p.len() > 1 && matches!(p[0], b'M' | b'U' | b'Z') && (p[0] == b'U' || p[1..].iter().all(u8::is_ascii_digit)));
        if !good { return Err(Fault::with(codes::INVECODEVAL, v)) }
        if self.ecode.is_empty() {
            self.levs.clear();
            self.ecode = v.to_vec();
        } else {
            self.ecode.extend_from_slice(&v[1..]);
        }
        err(codes::SETECODE)
    }

    /// $ETRAP and $ZTRAP exclude each other: setting one empties the other until the frame ends.
    pub fn set_trap(&mut self, old_style: bool, v: &Val) -> R<()> {
        let text = crate::eval::text_rc(v);
        if !text.is_empty() { self.compile(&text)?; }
        let other = if old_style { &self.etrap } else { &self.ztrap };
        if !other.is_empty() { self.new_trap() }
        if old_style { (self.ztrap, self.etrap) = (text, Rc::from(&b""[..])) } else { (self.etrap, self.ztrap) = (text, Rc::from(&b""[..])) }
        Ok(())
    }
    pub fn new_trap(&mut self) {
        let from = self.top().saves;
        if self.saves[from..].iter().any(|s| matches!(s, Save::Etrap(..))) { return }
        self.saves.push(Save::Etrap(self.etrap.clone(), self.ztrap.clone()));
    }

    // ---- $STACK and places ----

    /// `label+offset^routine` for a frame; an XECUTE string counts as the line that started it.
    pub fn place(&self, i: usize) -> Vec<u8> {
        match self.routine_frame(i) { Some(r) => self.line_place(r), None => b"+1^GTM$DMOD".to_vec() }
    }
    pub fn line_place(&self, i: usize) -> Vec<u8> {
        let f = &self.frames[i];
        let r = f.rtn.as_ref().expect("routine_frame checked");
        let mut o = vec![];
        let at = (0..=f.line).rev().find(|l| r.lines[*l].label.is_some());
        match at {
            Some(l) => {
                o.extend(m_parse::sym_bytes(r.lines[l].label.expect("found above")));
                if f.line > l { o.extend(format!("+{}", f.line - l).bytes()) }
            }
            None => o.extend(format!("+{}", f.line + 1).bytes()),
        }
        o.push(b'^');
        o.extend(m_parse::sym_bytes(r.name));
        o
    }
    fn live_level(&self, i: usize) -> Lev {
        let f = &self.frames[i];
        let how = match f.kind {
            _ if i == 0 => self.ses.how.clone(),
            Kind::Run | Kind::Do | Kind::Block => b"DO".to_vec(),
            Kind::Ext => b"$$".to_vec(),
            Kind::Xec => b"XECUTE".to_vec(),
            Kind::Direct => b"DIRECT".to_vec(),
        };
        let (place, mcode) = match (&f.rtn, &f.text) {
            (Some(r), _) => (self.line_place(i), r.src.get(f.line).cloned().unwrap_or_default()),
            (None, Some(t)) => (b"@".to_vec(), t.to_vec()),
            (None, None) => (self.place(i), vec![]),
        };
        Lev { how, place, mcode, ecode: vec![] }
    }
    pub fn stack_fn(&self, n: i64, what: Option<&[u8]>) -> R<Vec<u8>> {
        let known = self.levs.len() as i64 - 1;
        let now = if self.levs_shut && known >= 0 { known } else { self.level() as i64 };
        if n < -1 { return Ok(vec![]) }
        if n == -1 && what.is_none() { return Ok(known.max(now).to_string().into_bytes()) }
        let l = if n == -1 { Lev::default() } else if n <= known { self.levs[n as usize].clone() } else if n <= now { self.live_level(n as usize) } else { Lev::default() };
        match what {
            None => Ok(l.how),
            Some(w) if w.eq_ignore_ascii_case(b"PLACE") => Ok(l.place),
            Some(w) if w.eq_ignore_ascii_case(b"MCODE") => Ok(l.mcode),
            Some(w) if w.eq_ignore_ascii_case(b"ECODE") => Ok(l.ecode),
            Some(w) => Err(Fault::with(codes::INVSTACODE, w)),
        }
    }

    // ---- ZGOTO ----

    pub fn zgoto(&mut self, z: &(Option<Ex>, Option<Entry>)) -> R<()> {
        let now = self.frames.len() as i64;
        let to = match &z.0 {
            None => 1,
            Some(e) => match self.ex(e)?.int()? { n if n < 0 => now + n, n => n },
        };
        if to < 0 { return err(codes::ZGOTOLTZERO) }
        if to > now { return err(codes::ZGOTOTOOBIG) }
        // Indirection gives a label here, not a whole entry reference.
        let target = match &z.1 { Some(e) => Some(self.find_plain(e, matches!(e.label, NameIr::Ind(_)))?), None => None };
        if to == 0 { return Err(Box::new(Stop::Exit(0))) }
        self.pop_to(to as usize);
        if target.is_none() { self.back_to_prompt() }
        if let Some((r, l)) = target {
            let f = self.top();
            (f.in_trap, f.prompted) = (false, false);
            let acts = f.acts;
            self.acts.truncate(acts);
            self.start_line(r, l);
        }
        Err(Box::new(Stop::Cut))
    }
}
