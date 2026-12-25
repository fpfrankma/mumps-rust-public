//! Transactions. The store does the data; here is what a restart needs: the stack and the local variables as they were at the
//! outermost TSTART.

use crate::code::{NameArg, TsIr, TsVars};
use crate::codes;
use crate::job::{Act, Frame, Held, Job, Naked, Save};
use crate::stop::{err, Fault, Stop, R};
use crate::vars::{Cell, Node};
use m_parse::Sym;
use m_value::{MErr, Val};
use std::rc::Rc;

/// After so many tries TRESTART is an error. What the store asks for itself is not limited: it lets the last try run alone.
const MAX_TRIES: u32 = 4;

pub struct Tp {
    /// TRESTARTs that failed because the transaction was not begun for it. They count as tries, but $TRESTART does not show them.
    refused: u32,
    /// Was the transaction started with a restart argument?
    again: bool,
    back: Back,
    place: Vec<u8>,
    /// One for each open TSTART.
    levels: Vec<Level>,
}
/// What there was at a TSTART.
struct Level {
    locks: Vec<Held>,
    /// How many of `Back::inner` and `Back::all` belong to the levels further out.
    inner: usize,
    all: usize,
}
#[derive(Clone)]
struct Back {
    /// How deep the stack was, and its top frame with what it was doing.
    depth: usize,
    frame: Frame,
    acts: Vec<Act>,
    saves: usize,
    /// Every variable that is to be restored: its cell and what was in it.
    vars: Vec<(Sym, Option<(Rc<Cell>, Node)>)>,
    /// The same for the names that further TSTARTs inside asked for. Those cells may belong to deeper frames, so they get
    /// their contents back but are not tied to the name again.
    inner: Vec<(Sym, Rc<Cell>, Node)>,
    /// `TSTART *`: names that did not exist then must go, except these, which a NEW was hiding.
    all: Vec<Vec<Sym>>,
    naked: Option<Naked>,
    test: bool,
}

impl Job {
    pub fn tstart(&mut self, t: &TsIr) -> R<()> {
        for p in &t.params { if let Some(e) = &p.val { self.ex(e)?; } }
        if self.store.t_level(self.id) == 0 {
            let names = self.restored(&t.restart)?;
            let f = self.top().clone();
            let back = Back {
                depth: self.frames.len(), acts: self.acts[f.acts..].to_vec(), frame: f, saves: self.saves.len(),
                vars: names.into_iter().map(|s| (s, self.vars.get(s).map(|c| (c.clone(), c.borrow().clone())))).collect(),
                inner: vec![], all: if matches!(t.restart, TsVars::All) { vec![vec![]] } else { vec![] },
                naked: self.naked.clone(), test: self.test,
            };
            let again = !matches!(t.restart, TsVars::NoRestart);
            self.tp = Some(Tp { refused: 0, again, back, place: self.place(self.level()), levels: vec![] });
            self.new_level(0, 0);
        } else {
            self.tstart_inside(t)?;
        }
        self.store.t_start(self.id)?;
        self.top().tstarts += 1;
        Ok(())
    }
    /// The variables that a TSTART wants back after a restart.
    fn restored(&mut self, t: &TsVars) -> R<Vec<Sym>> {
        match t {
            TsVars::NoRestart => Ok(vec![]),
            TsVars::All => Ok(self.vars.names()),
            TsVars::Names(n) => self.name_list(n),
        }
    }
    fn new_level(&mut self, inner: usize, all: usize) {
        let locks = self.locks.clone();
        if let Some(tp) = &mut self.tp { tp.levels.push(Level { locks, inner, all }) }
    }
    /// A TSTART inside a transaction adds its variables to those that a restart brings back, with what they hold now.
    fn tstart_inside(&mut self, t: &TsIr) -> R<()> {
        let names = self.restored(&t.restart)?;
        let Some(Tp { back: b, .. }) = &self.tp else { return Ok(()) };
        let (inner, all, from) = (b.inner.len(), b.all.len(), b.saves);
        let known = |s: &Sym| b.vars.iter().any(|v| v.0 == *s) || b.inner.iter().any(|v| v.0 == *s);
        let names: Vec<Sym> = names.into_iter().filter(|s| !known(s)).collect();
        let more: Vec<_> = names.into_iter().map(|s| { let c = self.vars.make(s).clone(); let n = c.borrow().clone(); (s, c, n) }).collect();
        let hidden = self.saves[from..].iter().flat_map(|s| match s {
            Save::Var(s, Some(_)) => vec![*s],
            Save::Others(o) => o.1.iter().map(|v| v.0).collect(),
            _ => vec![],
        }).collect();
        self.new_level(inner, all);
        if let Some(Tp { back: b, .. }) = &mut self.tp {
            b.inner.extend(more);
            if matches!(t.restart, TsVars::All) { b.all.push(hidden) }
        }
        Ok(())
    }

    pub fn name_list(&mut self, n: &[NameArg]) -> R<Vec<Sym>> {
        let mut out = vec![];
        for a in n {
            match a {
                NameArg::Name(s) => out.push(*s),
                NameArg::Ind(e) => {
                    let t = self.ex(e)?;
                    self.names_in(&crate::eval::text(&t), 0, &mut out)?;
                }
            }
        }
        Ok(out)
    }

    /// Names from indirection; one of them may be an indirection again.
    fn names_in(&mut self, t: &[u8], depth: usize, out: &mut Vec<Sym>) -> R<()> {
        if depth > 500 { return err(codes::STACKCRIT) }
        if let Some(rest) = t.strip_prefix(b"@") {
            let e = crate::lower::expr(&m_parse::parse_expr(rest)?);
            let v = self.ex(&e)?;
            return self.names_in(&crate::eval::text(&v), depth + 1, out);
        }
        out.extend(t.split(|c| *c == b',').filter(|p| !p.is_empty()).map(m_parse::intern));
        Ok(())
    }

    pub fn tcommit(&mut self) -> R<()> {
        let level = self.store.t_level(self.id);
        if level == 0 { return err(codes::TLVLZERO) }
        self.store.t_commit(self.id)?;
        self.tstarts_down_to(level - 1);
        self.levels_down_to(level - 1);
        if level == 1 { self.over() }
        Ok(())
    }

    pub fn trollback(&mut self, to: Option<i64>) -> R<()> {
        let level = self.store.t_level(self.id) as i64;
        if level == 0 { return err(codes::TLVLZERO) }
        let to = match to { None => 0, Some(n) if n < 0 => level + n, Some(n) => n };
        if to >= level {
            return Err(Fault::args(codes::INVROLLBKLVL, [to.to_string().into_bytes(), level.to_string().into_bytes()]));
        }
        if to < 0 {
            return Err(Fault::args(codes::TROLLBK2DEEP, [(level - to).to_string().into_bytes(), level.to_string().into_bytes()]));
        }
        self.store.t_rollback(self.id, to as u32)?;
        self.tstarts_down_to(to as u32);
        if let Some(l) = self.levels_down_to(to as u32) { self.locks_back_to(&l.locks) }
        if to == 0 { self.over() }
        // Also when only an inner level is rolled back. This is odd behavior, but our aim is to do what YottaDB does.
        self.naked = None;
        Ok(())
    }

    fn over(&mut self) {
        self.tp = None;
        self.tries = 0;
    }
    /// Forgets the TSTARTs above this level. Returns the outermost of them.
    fn levels_down_to(&mut self, level: u32) -> Option<Level> {
        let tp = self.tp.as_mut()?;
        if tp.levels.len() <= level as usize { return None }
        let l = tp.levels.drain(level as usize..).next()?;
        if level > 0 {
            tp.back.inner.truncate(l.inner);
            tp.back.all.truncate(l.all);
        }
        Some(l)
    }
    /// The locks held at the last TSTART that is still open.
    pub fn locks_before(&self) -> &[Held] { self.tp.as_ref().and_then(|t| t.levels.last()).map_or(&[], |l| &l.locks) }

    /// Frames remember their TSTARTs only while those are open.
    fn tstarts_down_to(&mut self, level: u32) {
        let mut open: u32 = self.frames.iter().map(|f| f.tstarts).sum();
        for f in self.frames.iter_mut().rev() {
            while open > level && f.tstarts > 0 { f.tstarts -= 1; open -= 1 }
        }
    }
    /// A level goes away through an error or ZGOTO, or its trap has ended: the `n` transactions that began there and are still
    /// open are rolled back, without a word. This is odd behavior, but our aim is to do what YottaDB does.
    pub fn give_up(&mut self, n: u32) {
        if n == 0 { return }
        let level = self.store.t_level(self.id);
        // It fails only if there is no transaction any more, which is what we want.
        if level > 0 { let _ = self.trollback(Some(level.saturating_sub(n) as i64)); }
    }

    /// The command TRESTART.
    pub fn trestart(&mut self) -> R<()> {
        if self.store.t_level(self.id) == 0 { return err(codes::TLVLZERO) }
        if let Err(e) = self.can_restart() { return Err(self.at_tstart(e)) }
        if self.tries >= MAX_TRIES { return err(codes::TRESTMAX) }
        self.store.t_restart(self.id)?;
        Err(Box::new(Stop::Restart))
    }
    /// That a transaction cannot be restarted is noticed when all is back at its TSTART, except the variables, which that
    /// did not ask for: the error is raised there. This is odd behavior, but our aim is to do what YottaDB does.
    #[cold]
    fn at_tstart(&mut self, e: Box<Stop>) -> Box<Stop> {
        if !matches!(&*e, Stop::Err(f) if f.e.code.num == codes::TRESTNOT.num) { return e }
        let Some(mut tp) = self.tp.take() else { return e };
        if tp.refused >= MAX_TRIES {
            self.tp = Some(tp);
            return MErr::new(codes::TRESTMAX).into();
        }
        tp.refused += 1;
        if let Err(e) = self.store.t_rollback(self.id, 0).and_then(|_| self.store.t_start(self.id)) { return e.into() }
        self.tstarts_down_to(0);
        self.go_back(tp.back.clone());
        self.top().tstarts = 1;
        tp.levels.truncate(1);
        tp.back.inner.clear();
        tp.back.all.clear();
        if let Some(l) = tp.levels.first() { self.locks_back_to(&l.locks) }
        self.tp = Some(tp);
        e
    }
    fn can_restart(&self) -> R<()> {
        // Only $ETRAP counts as handling the error; from $ZTRAP a restart works with $ECODE set. This is odd behavior, but our
        // aim is to do what YottaDB does.
        if self.trap_at.is_some() && !self.ecode.is_empty() { return err(codes::TPRESTNESTERR) }
        match &self.tp {
            Some(Tp { again: true, .. }) => Ok(()),
            tp => {
                let from = tp.as_ref().map_or(vec![], |t| t.place.clone());
                let more = MErr { code: codes::TRESTLOC, args: vec![from, self.place(self.level())] };
                Err(Fault::chain(MErr::new(codes::TRESTNOT), &more))
            }
        }
    }

    /// Puts everything back to the outermost TSTART, which then runs again.
    ///
    /// False if it does not: when the level of that TSTART has started its $ETRAP since then, and the trap has not been left with
    /// GOTO, YottaDB has nowhere to go back to. The transaction is over, and the level ends without a word. This is odd
    /// behavior, but our aim is to do what YottaDB does.
    pub fn tp_again(&mut self) -> R<bool> {
        if let Err(e) = self.can_restart() {
            // The store has given the transaction up already, so it is over here too.
            self.trollback(Some(0)).or_else(|_| self.store.t_rollback(self.id, 0).map_err(Into::<Box<Stop>>::into))?;
            self.over();
            return Err(e);
        }
        if self.store.t_level(self.id) > 0 { self.store.t_rollback(self.id, 0)? }
        let tp = self.tp.take().expect("can_restart looked");
        self.tstarts_down_to(0);
        let trapped = self.go_back(tp.back);
        if let Some(l) = tp.levels.first() { self.locks_back_to(&l.locks) }
        if trapped {
            (self.naked, self.tries) = (None, 0);
            return self.end_level().map(|_| false);
        }
        self.tries += 1;
        Ok(true)
    }
    /// The stack and the variables as they were at the outermost TSTART. True if its level has started its $ETRAP since then.
    fn go_back(&mut self, b: Back) -> bool {
        while self.frames.len() > b.depth { self.pop() }
        let trapped = self.top().in_trap && !b.frame.in_trap && self.ends_after_trap();
        self.unsave(b.saves);
        self.acts.truncate(b.frame.acts);
        self.acts.extend(b.acts);
        self.test = b.test;
        self.naked = b.naked;
        *self.top() = b.frame;
        if let Some(hidden) = b.all.first() {
            let known = |s: Sym| b.vars.iter().any(|v| v.0 == s) || b.inner.iter().any(|v| v.0 == s) || hidden.contains(&s);
            for s in self.vars.names() { if !known(s) { self.vars.make(s).replace(Node::default()); } }
        }
        for (_, cell, node) in b.inner { cell.replace(node); }
        for (s, was) in b.vars {
            match was {
                Some((cell, node)) => {
                    cell.replace(node);
                    self.vars.bind(s, Some(cell));
                }
                None => if let Some(c) = self.vars.get(s) { c.replace(Node::default()); },
            }
        }
        trapped
    }

    /// Releases the locks taken since the transaction began. Those released since then are not taken again.
    fn locks_back_to(&mut self, was: &[Held]) {
        for l in self.locks.clone() {
            let (count, z) = was.iter().find(|w| w.name == l.name).map_or((0, false), |w| (w.count, w.z));
            for _ in count..l.count { self.let_go(&l.name, false, false) }
            if l.z && !z { self.let_go(&l.name, true, true) }
        }
    }

    pub fn trollback_arg(&mut self, v: Option<Val>) -> R<()> {
        let n = match v { Some(v) => Some(v.int()?), None => None };
        self.trollback(n)
    }
}
