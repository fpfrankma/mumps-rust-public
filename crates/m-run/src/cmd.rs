//! Commands that do not touch the stack.

use crate::code::*;
use crate::codes;
use crate::dev::Param;
use crate::eval::{string, text};
use crate::job::{Given, Job, Kind};
use crate::refs::Loc;
use crate::session::Session;
use crate::stop::{err, Fault, Stop, R};
use m_parse::{LockKind, LockOp};
use m_store::lock::LockName;
use m_value::{func, subs, Val};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

/// A SET target with everything evaluated but the value.
enum Goal {
    Loc(Loc),
    Piece(Loc, Val, i64, i64),
    Extract(Loc, i64, i64),
    Sv(Sv),
}

/// How often one job can hold the same lock.
const MAX_COUNT: usize = 511;

impl Job {
    pub fn simple(&mut self, k: &K) -> R<()> {
        match k {
            K::Set(s) => self.set(s)?,
            K::Write(w) => self.write(w)?,
            K::Read(_) => unreachable!("the loop does it"),
            K::Raise(c) => return err(*c),
            K::New(s) => self.new_name(*s),
            K::NewAll => self.new_except(vec![]),
            K::NewExcept(n) => { let n = self.name_list(n)?; self.new_except(n) }
            K::NewSv(v) => self.new_special(*v)?,
            K::Kill(v) => {
                if let VRef::L(s, k) = v {
                    if k.is_empty() {
                        if let Some(c) = self.vars.get(*s) { c.replace(Default::default()); }
                        return Ok(());
                    }
                }
                let l = self.locate_find(v)?;
                self.kill(&l, false)?;
            }
            K::KillNode(v) => { let l = self.locate_find(v)?; self.kill(&l, true)? }
            K::KillAll => self.kill_except(&[]),
            K::KillExcept(n) => { let n = self.name_list(n)?; self.kill_except(&n) }
            K::Merge(m) => self.merge(&m.0, &m.1)?,
            K::LockAll(k) => self.unlock_all(*k)?,
            K::Lock(k, l) => self.lock(*k, l)?,
            K::Hang(e) => { let v = self.ex(e)?; self.hang(&v)? }
            K::Halt => return Err(Box::new(Stop::Exit(0))),
            K::Open(d) => {
                let (dev, params) = self.device("OPEN", d)?;
                let t = self.timeout(&d.timeout)?;
                let m = self.mnemonic(d)?;
                let ok = self.dev.open(&dev, &params, t, m.as_deref())?;
                if t.is_some() { self.test = ok }
            }
            K::Use(d) => {
                let (dev, params) = self.device("USE", d)?;
                let m = self.mnemonic(d)?;
                self.dev.use_dev(&dev, &params, m.as_deref())?;
            }
            K::Close(d) => { let (dev, params) = self.device("CLOSE", d)?; self.dev.close(&dev, &params)? }
            K::Job(j) => self.start_job(j)?,
            K::View(a) => {
                for a in a {
                    let mut v = vec![];
                    for e in a { v.push(self.ex(e)?) }
                    self.view(&v)?;
                }
            }
            K::TCommit => self.tcommit()?,
            K::TRestart => self.trestart()?,
            K::TRollback(e) => { let v = match e { Some(e) => Some(self.ex(e)?), None => None }; self.trollback_arg(v)? }
            K::ZWrite(a) => self.zwrite(a)?,
            other => unreachable!("{other:?} is handled by the main loop"),
        }
        Ok(())
    }

    // ---- SET ----

    /// `S X(e)=v`
    #[inline]
    pub fn set_one(&mut self, s: m_parse::Sym, ab: &(Ex, Ex)) -> R<()> {
        let key = match self.ex(&ab.0) {
            Ok(k) => [k],
            Err(e) if crate::lower::changes(&ab.1) => return Err(e),
            Err(e) => return self.unset(&ab.0, std::slice::from_ref(&ab.1), e),
        };
        let v = self.ex(&ab.1)?;
        self.vars.make(s).borrow_mut().make(&key).val = Some(v);
        Ok(())
    }
    /// The ordinary form of a SET that `append` could not do.
    #[cold]
    fn set_plain(&mut self, k: &K) -> R<()> {
        match k {
            K::SetL(s, e) => { let v = self.ex(e)?; self.vars.make(*s).borrow_mut().val = Some(v); Ok(()) }
            K::SetL1(s, ab) => self.set_one(*s, ab),
            K::Set(s) => self.set(s),
            other => self.simple(other),
        }
    }
    /// `S X=X_Y`: puts Y behind what X holds. If anything is not as it should be, the ordinary SET finds out what.
    #[inline(never)]
    pub fn append(&mut self, k: &K) -> R<()> {
        let Some((s, subs, from)) = crate::lower::appended(k) else { return self.set_plain(k) };
        let done = match subs {
            [] => self.append_to(s, &[], from)?,
            [e] => match self.ex(e) { Ok(v) => self.append_to(s, &[v], from)?, Err(_) => false },
            _ => match self.subs(subs) { Ok(v) => self.append_to(s, &v, from)?, Err(_) => false },
        };
        if done { Ok(()) } else { self.set_plain(k) }
    }
    /// False if the variable has no value; nothing has been evaluated then.
    fn append_to(&mut self, s: m_parse::Sym, key: &[Val], from: &Ex) -> R<bool> {
        if !self.vars.get(s).is_some_and(|c| c.borrow().at(key).is_some_and(|n| n.val.is_some())) { return Ok(false) }
        let more = match from {
            Ex::Cat(p) | Ex::CatLate(p) if p.len() == 2 => self.ex(&p[1])?,
            Ex::Cat(p) => self.concat(&p[1..])?,
            // Beside a function variables are read after it.
            Ex::CatLate(p) => self.concat_late(&p[1..])?,
            _ => return Ok(false),
        };
        if let Some(c) = self.vars.get(s) {
            if let Some(v) = c.borrow_mut().at_mut(key).and_then(|n| n.val.as_mut()) { v.append(&text(&more))?; return Ok(true) }
        }
        // The function has killed it.
        let mut v = self.missing(s, key)?;
        v.append(&text(&more))?;
        self.vars.make(s).borrow_mut().make(key).val = Some(v);
        Ok(true)
    }
    fn set(&mut self, s: &SetIr) -> R<()> {
        if let [t] = &s.to[..] {
            let g = match self.goal(t) { Ok(g) => g, Err(e) => return self.no_goal(t, &s.from, e) };
            let v = match self.ex(&s.from) { Ok(v) => v, Err(e) => return self.no_value(&s.to, g, &s.from, e) };
            return self.reach(g, v);
        }
        let mut goals = Vec::with_capacity(s.to.len());
        for t in &s.to { goals.push(self.goal(t)?) }
        let v = match self.ex(&s.from) { Ok(v) => v, Err(e) => return match goals.into_iter().next() { Some(g) => self.no_value(&s.to, g, &s.from, e), None => Err(e) } };
        for g in goals { self.reach(g, v.clone())? }
        Ok(())
    }
    /// The value is a variable without one, which shows only after the first target has been referred to.
    #[cold]
    fn no_value(&mut self, to: &[Tgt], first: Goal, from: &Ex, e: Box<Stop>) -> R<()> {
        if !crate::refs::unread_ex(from, &e) || matches!(to[0], Tgt::Ind(_) | Tgt::Var(VRef::Ind(_))) { return Err(e) }
        match first {
            Goal::Loc(l) => if let Loc::G(g) = self.settle(l)? { self.check_null(&g, "Update")? },
            // Such a range never uses the value.
            Goal::Piece(_, _, a, b) | Goal::Extract(_, a, b) if a > b || b < 1 => return if to.len() == 1 { Ok(()) } else { Err(e) },
            Goal::Piece(l, ..) | Goal::Extract(l, ..) => { self.settle(l)?; }
            Goal::Sv(_) => {}
        }
        Err(e)
    }
    /// A subscript or delimiter without a value: an error further right comes first, unless the right side has effects of its own.
    #[cold]
    fn no_goal(&mut self, t: &Tgt, from: &Ex, e: Box<Stop>) -> R<()> {
        let (v, delim, a, b) = match t {
            Tgt::Var(v) => (v, None, &None, &None),
            Tgt::Extract { v, from, to, .. } => (v, None, from, to),
            Tgt::Piece { v, delim, from, to, .. } => (v, Some(delim), from, to),
            Tgt::Ind(x) if !crate::lower::changes(x) => {
                let Ok(v) = self.ex(x).and_then(|t| self.ref_text(&crate::eval::text_rc(&t))) else { return Err(e) };
                if matches!(&*v, VRef::G(_)) { self.first_right(from, &e)? }
                return Err(self.half(&v, e));
            }
            _ => return Err(e),
        };
        let unread_delim = delim.is_some_and(|d| crate::refs::unread_ex(d, &e));
        if !unread_delim && !crate::refs::unread(v, &e) {
            if let VRef::Ind(i) = v {
                let to = if crate::lower::changes(&i.name) { None } else { self.ex(&i.name).and_then(|t| self.ref_text(&crate::eval::text_rc(&t))).ok() };
                if matches!(to.as_deref(), Some(VRef::G(_))) { self.first_right(from, &e)? }
            }
            return Err(self.half(v, e));
        }
        if let Some(d) = delim { if !matches!(d, Ex::L(_)) { self.ex(d)?; } }
        let first = self.int_or(a, 1)?;
        let empty = self.int_or(b, first)? < first.max(1);
        let changes = crate::lower::changes(from);
        if !changes && !matches!(from, Ex::L(_)) { self.ex(from)?; }
        // A range that cannot match anything: neither the variable nor the delimiter is looked at.
        if empty { return Ok(()) }
        if unread_delim { self.locate(v)?; return Err(e) }
        // The right side may have given a naked reference something to refer to.
        let e = match v {
            // If it could change variables, the subscripts were read before it, and so before the reference is begun.
            VRef::G(crate::code::GRef::Naked(s)) if changes => return Err(self.subs(s).err().unwrap_or(e)),
            VRef::G(_) if changes => return Err(e),
            _ => match self.loc(v) { Err(new) if !matches!(v, VRef::Ind(_)) => new, _ => e },
        };
        Err(self.half(v, e))
    }
    /// With an indirect global as target that has a subscript without a value, an error on the right comes first too.
    fn first_right(&mut self, from: &Ex, e: &Stop) -> R<()> {
        let undefined = matches!(e, Stop::Err(f) if f.e.code.num == codes::LVUNDEF.num);
        if undefined && !crate::lower::changes(from) { self.ex(from)?; }
        Ok(())
    }
    fn int_or(&mut self, e: &Option<Ex>, d: i64) -> R<i64> { match e { Some(e) => Ok(self.ex(e)?.int()?), None => Ok(d) } }
    fn goal(&mut self, t: &Tgt) -> R<Goal> {
        Ok(match t {
            Tgt::Var(v) => Goal::Loc(self.loc(v)?),
            Tgt::Piece { v, delim, from, to, .. } => {
                let l = self.loc(v)?;
                let d = self.ex(delim)?;
                let a = self.int_or(from, 1)?;
                Goal::Piece(l, d, a, self.int_or(to, a)?)
            }
            Tgt::Extract { v, from, to, .. } => {
                let l = self.loc(v)?;
                let a = self.int_or(from, 1)?;
                Goal::Extract(l, a, self.int_or(to, a)?)
            }
            Tgt::Sv(v) => Goal::Sv(*v),
            Tgt::Ind(e) => {
                let v = self.ex(e)?;
                let r = self.ref_text(&crate::eval::text_rc(&v))?;
                Goal::Loc(self.loc(&r)?)
            }
        })
    }
    fn reach(&mut self, g: Goal, v: Val) -> R<()> {
        match g {
            Goal::Loc(l) => { let l = self.settle(l)?; self.put(&l, v) }
            Goal::Sv(s) => self.set_special(s, &v),
            // A range that cannot match anything: the variable is not even referred to.
            Goal::Piece(_, _, a, b) | Goal::Extract(_, a, b) if a > b || b < 1 => Ok(()),
            Goal::Piece(l, d, a, b) => self.change(l, |old| func::set_piece(old, &text(&d), a, b, &text(&v))),
            Goal::Extract(l, a, b) => {
                if let Loc::L(s, k) = &l {
                    let here = self.vars.get(*s).is_some_and(|c| c.borrow_mut().at_mut(k).and_then(|n| n.val.as_mut()).is_some_and(|x| x.set_extract(a, b, &text(&v))));
                    if here { return Ok(()) }
                }
                self.change(l, |old| func::set_extract(old, a, b, &text(&v)))
            }
        }
    }
    fn change(&mut self, l: Loc, f: impl FnOnce(&[u8]) -> Vec<u8>) -> R<()> {
        let l = self.settle(l)?;
        let old = self.peek(&l)?.unwrap_or_else(Val::empty);
        let new = string(f(&text(&old)))?;
        self.put(&l, new)
    }

    fn kill_except(&mut self, keep: &[m_parse::Sym]) {
        // Another name of a kept variable keeps its value as well: it is the same variable.
        let kept: Vec<_> = keep.iter().filter_map(|s| self.vars.get(*s).cloned()).collect();
        for s in self.vars.live().to_vec() {
            if keep.contains(&s) { continue }
            if let Some(c) = self.vars.get(s) {
                if !kept.iter().any(|k| std::rc::Rc::ptr_eq(k, c)) { c.replace(Default::default()); }
            }
        }
    }

    // ---- input and output ----

    fn write(&mut self, w: &Io) -> R<()> {
        match w {
            Io::Text(e) => { let v = self.ex(e)?; self.dev.write(&text(&v))? }
            Io::Parts(n, parts) => self.scope(*n, |j| parts.iter().try_for_each(|e| { let v = j.ex(e)?; Ok(j.dev.write(&text(&v))?) }))?,
            Io::Line => self.dev.newline()?,
            Io::Page => self.dev.page()?,
            Io::Tab(e) => { let n = self.ex(e)?.int()?; self.dev.tab(n)? }
            Io::Char(e) => { let n = self.ex(e)?.int()?; self.dev.write_char(n)? }
            Io::Control(n, a) => {
                let a = self.subs(a)?;
                if let Some(t) = self.dev.control_test(n, &a)? { self.test = t }
            }
        }
        Ok(())
    }
    pub fn read(&mut self, r: &ReadIr) -> R<()> {
        let l = self.loc(&r.v)?;
        let count = match &r.count { Some(e) => Some(self.ex(e)?.int()?), None => None };
        let t = self.timeout(&r.timeout)?;
        let got = if r.star { self.dev.read_char(t).map(|(c, ok)| (Val::from(c), ok)) } else { self.dev.read(count, t).map(|(s, ok)| (Val::str(&s), ok)) };
        let (v, ok) = match got {
            Ok(x) => x,
            Err(e) if e.code.num == codes::CTRLC.num && self.dev.interrupt.load(Relaxed) => {
                self.interrupted()?;
                return Err(Box::new(Stop::Cut));
            }
            Err(_) if self.dev.halted() => return Err(Box::new(Stop::Exit(0))),
            Err(e) => return Err(e.into()),
        };
        if t.is_some() { self.test = ok }
        let l = self.settle(l)?;
        self.put(&l, v)
    }
    fn device(&mut self, verb: &str, d: &DevIr) -> R<(Vec<u8>, Vec<Param>)> {
        let dev = self.ex(&d.dev)?.bytes().into_owned();
        Ok((dev, self.params_of(verb, &d.params)?))
    }
    fn mnemonic(&mut self, d: &DevIr) -> R<Option<Vec<u8>>> {
        match &d.mnemonic { Some(m) => Ok(Some(self.ex(m)?.bytes().into_owned())), None => Ok(None) }
    }
    pub fn params(&mut self, p: &[ParIr]) -> R<Vec<Param>> { self.params_of("JOB", p) }
    fn params_of(&mut self, verb: &str, p: &[ParIr]) -> R<Vec<Param>> {
        let mut out = vec![];
        for p in p {
            // `O dev:@x`: the text holds one parameter, or several in parentheses.
            if let (None, Some(Ex::Ind(i))) = (&p.key, &p.val) {
                if i.subs.is_none() {
                    let t = self.ex(&i.name)?;
                    let more = crate::lower::params(&m_parse::parse_params(verb, &text(&t))?);
                    out.extend(self.params_of(verb, &more)?);
                    continue;
                }
            }
            let val = match &p.val { Some(e) => Some(self.ex(e)?), None => None };
            out.push(Param { key: p.key.clone(), val });
        }
        Ok(out)
    }
    /// None: wait as long as it takes. Negative times count as 0.
    pub fn timeout(&mut self, e: &Option<Ex>) -> R<Option<Duration>> {
        let Some(e) = e else { return Ok(None) };
        let v = self.ex(e)?;
        Ok(Some(seconds(&v)?))
    }

    fn hang(&mut self, v: &Val) -> R<()> {
        self.dev.flush()?;
        let end = Instant::now() + seconds(v)?;
        // In slices, so that Ctrl-C and a request to stop get through.
        loop {
            let left = end.saturating_duration_since(Instant::now());
            self.must_end()?;
            if left.is_zero() || self.dev.interrupt.load(Relaxed) { return Ok(()) }
            std::thread::sleep(left.min(Duration::from_millis(50)));
        }
    }

    // ---- LOCK ----

    pub fn lock_name(&mut self, v: &VRef) -> R<LockName> {
        // A name in LOCK is not a reference: the naked indicator stays.
        let l = self.loc(v)?;
        Ok(match self.resolve(l)? {
            Loc::L(s, k) => LockName { global: false, name: m_parse::sym_bytes(s).to_vec(), key: subs::encode(&k) },
            Loc::G(g) => LockName { global: true, name: g.name.to_vec(), key: g.key },
            _ => return err(codes::VAREXPECTED),
        })
    }
    /// Gives everything up that LOCK or ZALLOCATE holds, unless a transaction forbids it.
    fn unlock_all(&mut self, k: LockKind) -> R<()> {
        if k == LockKind::ZAllocate { return Ok(()) }
        let z = k == LockKind::ZDeallocate;
        if self.locks_before().iter().any(|l| if z { l.z } else { l.count > 0 }) { return err(codes::TPLOCK) }
        for n in self.locks.iter().map(|l| l.name.clone()).collect::<Vec<_>>() { self.let_go(&n, z, true) }
        Ok(())
    }
    /// Gives up one count of LOCK (or all of them), or the hold of ZALLOCATE.
    pub fn let_go(&mut self, n: &LockName, z: bool, all: bool) {
        let Some(i) = self.locks.iter().position(|l| l.name == *n) else { return };
        // The one touched last stands last.
        let mut l = self.locks.remove(i);
        let times = if z { std::mem::take(&mut l.z) as u32 } else if all { std::mem::take(&mut l.count) } else { let c = l.count.min(1); l.count -= c; c };
        if l.count > 0 || l.z { self.locks.push(l) }
        for _ in 0..times { self.eng.locks.release(self.id, std::slice::from_ref(n)) }
    }
    /// Would releasing these touch a lock from before the last TSTART?
    fn check_release(&self, names: &[LockName], z: bool) -> R<()> {
        for b in self.locks_before() {
            let times = names.iter().filter(|n| **n == b.name).count() as u32;
            let now = self.locks.iter().find(|l| l.name == b.name).map_or(0, |l| l.count);
            if times > 0 && if z { b.z } else { b.count > 0 && now < b.count + times } { return err(codes::TPLOCK) }
        }
        Ok(())
    }
    fn lock(&mut self, kind: LockKind, l: &LockIr) -> R<()> {
        let mut names = Vec::with_capacity(l.names.len());
        for v in &l.names { names.push(self.lock_name(v)?) }
        let limited = l.timeout.is_some();
        let t = self.lock_timeout(&l.timeout)?;
        let z = kind == LockKind::ZAllocate;
        if kind == LockKind::ZDeallocate || (kind == LockKind::Lock && l.op == LockOp::Minus) {
            let z = kind == LockKind::ZDeallocate;
            // Whatever comes of it, the names count as touched, in this order.
            for n in &names {
                if let Some(i) = self.locks.iter().position(|l| l.name == *n) { let l = self.locks.remove(i); self.locks.push(l) }
            }
            self.check_release(&names, z)?;
            for n in &names { self.let_go(n, z, false) }
            if limited { self.test = true }
            return Ok(());
        }
        // A name given twice counts twice only with a plus.
        if z || l.op == LockOp::Replace {
            for i in (1..names.len()).rev() { if names[..i].contains(&names[i]) { names.remove(i); } }
        }
        if !z && l.op == LockOp::Replace { self.unlock_all(LockKind::Lock)? }
        // What ZALLOCATE already holds is not taken again.
        if z { names.retain(|n| !self.locks.iter().any(|l| l.z && l.name == *n)) }
        self.check_count(&names)?;
        let got = names.is_empty() || self.wait_for_locks(&names, t)?;
        if got { self.lock_stats.0 += 1 } else { self.lock_stats.1 += 1 }
        if got { for n in names { self.keep_lock(n, z) } }
        if limited { self.test = got }
        Ok(())
    }
    /// A negative time does not mean zero here: LOCK waits as if there were none.
    fn lock_timeout(&mut self, e: &Option<Ex>) -> R<Option<Duration>> {
        let Some(e) = e else { return Ok(None) };
        let v = self.ex(e)?;
        if v.num()?.is_neg() { return Ok(None) }
        Ok(Some(seconds(&v)?))
    }
    fn check_count(&self, names: &[LockName]) -> R<()> {
        for l in &self.locks {
            if l.count as usize + names.iter().filter(|n| **n == l.name).count() <= MAX_COUNT { continue }
            let mut more = b",%YDB-I-LOCKIS, \t\tResource name: ".to_vec();
            more.extend(crate::refs::lock_text(&l.name));
            return Err(Box::new(Stop::Err(Fault { e: m_value::MErr::with(codes::LOCKINCR2HIGH, MAX_COUNT.to_string()), more })));
        }
        Ok(())
    }
    fn keep_lock(&mut self, n: LockName, z: bool) {
        let mut l = match self.locks.iter().position(|l| l.name == n) {
            Some(i) => self.locks.remove(i),
            None => crate::job::Held { name: n, count: 0, z: false },
        };
        if z { l.z = true } else { l.count += 1 }
        self.locks.push(l);
    }
    /// Waits in slices, so that a request to stop gets through.
    fn wait_for_locks(&mut self, names: &[LockName], t: Option<Duration>) -> R<bool> {
        if self.eng.locks.acquire(self.id, names, Some(Duration::ZERO)) { return Ok(true) }
        self.dev.flush()?;
        let end = t.and_then(|t| Instant::now().checked_add(t));
        loop {
            let left = end.map(|e| e.saturating_duration_since(Instant::now()));
            let slice = left.unwrap_or(Duration::MAX).min(Duration::from_millis(500));
            if self.eng.locks.acquire(self.id, names, Some(slice)) { return Ok(true) }
            if left.is_some_and(|l| l <= slice) { return Ok(false) }
            self.must_end()?;
        }
    }

    // ---- JOB ----

    fn start_job(&mut self, j: &JobIr) -> R<()> {
        self.sv.quiet = true;
        let found = self.find_entry(&j.call.to);
        self.sv.quiet = false;
        // An entry that is not there is reported after everything else has been looked at.
        let missing = |f: &Fault| [codes::LABELMISSING.num, codes::LABELUNKNOWN.num, codes::OFFSETINV.num, codes::ZLINKFILE.num].contains(&f.e.code.num);
        let found = match found {
            Err(s) if matches!(&*s, Stop::Err(f) if missing(f)) => None,
            r => Some(r?),
        };
        let given = match &j.call.args { Some(a) => Some(self.actuals(a, false)?), None => None };
        let params = self.params(&j.params)?;
        let timeout = self.timeout(&j.timeout)?;
        let args = match given { Some(g) => Some(texts(g)?), None => None };
        let find = |keys: &[&str]| {
            let hit = params.iter().find(|p| p.key.as_deref().is_some_and(|k| keys.iter().any(|x| x.as_bytes() == k)));
            hit.and_then(|p| p.val.as_ref()).map(|v| text(v).to_vec()).filter(|v| !v.is_empty())
        };
        let input = find(&["INPUT", "IN", "INP"]).unwrap_or(b"/dev/null".to_vec());
        self.dev.check_job_input(&input)?;
        let Some((rtn, line)) = found else {
            let more = b",%YDB-I-TEXT, Job error in routine or label or offset specification.".to_vec();
            return Err(Box::new(Stop::Err(Fault { e: m_value::MErr::new(codes::JOBFAIL), more })));
        };
        let name = m_parse::sym_bytes(rtn.name).to_vec();
        let shown: Vec<u8> = name.iter().map(|c| if *c == b'%' { b'_' } else { *c }).collect();
        let output = find(&["OUTPUT", "OUT"]).unwrap_or([&shown[..], b".mjo"].concat());
        let error = find(&["ERROR", "ERR"]).unwrap_or([&shown[..], b".mje"].concat());
        let zgbl = find(&["GBLDIR"]).unwrap_or(self.sv.zgbldir.clone());
        let zdir = match find(&["DEFAULT", "DEF"]) {
            Some(d) => self.dev.dir.join(crate::svn::text_path(&d)),
            None => self.dev.dir.clone(),
        };
        let (dirs, zro, parent, id) = (self.sv.dirs.clone(), self.sv.zroutines.clone(), self.id, self.eng.new_job_id());
        self.dev.flush()?;
        let devices = move |ses: &Session| crate::dev::Devices::for_job(ses, &zdir, &input, &output, &error);
        let started = self.eng.spawn(id, self.ses.clone(), devices, move |job| {
            job.sv.zroutines = zro;
            job.sv.dirs = dirs;
            job.sv.zgbldir = zgbl;
            job.sv.parent = parent;
            job.sv.interactive = false;
            job.run_at(&name, line, args)
        });
        started?;
        if timeout.is_some() { self.test = true }
        self.sv.zjob = id;
        Ok(())
    }

    /// Body of a job started with JOB: the routine is loaded again in this thread.
    fn run_at(&mut self, name: &[u8], line: usize, args: Option<Vec<Option<Vec<u8>>>>) -> i32 {
        let r = self.begin_at(name, line, args).and_then(|_| self.go(0));
        self.finish(r)
    }
    fn begin_at(&mut self, name: &[u8], line: usize, args: Option<Vec<Option<Vec<u8>>>>) -> R<()> {
        let rtn = self.routine(m_parse::intern(name))?;
        if line >= rtn.lines.len() { return err(codes::LABELUNKNOWN) }
        if let Some(a) = args {
            let given = a.into_iter().map(|x| x.map_or(Given::Omit, |x| Given::Val(Val::str(&x)))).collect();
            return self.enter(Kind::Run, rtn, line, given);
        }
        self.push(Kind::Run, None, 0, 0)?;
        self.start_line(rtn, line);
        Ok(())
    }
}

/// Values do not cross threads, their text does.
fn texts(g: Vec<Given>) -> R<Vec<Option<Vec<u8>>>> {
    g.into_iter().map(|x| match x {
        Given::Omit => Ok(None),
        Given::Val(x) => Ok(Some(text(&x).to_vec())),
        Given::Cell(_) => err(codes::JOBACTREF),
    }).collect()
}

pub fn seconds(v: &Val) -> R<Duration> {
    let ms = v.num()?.mul(m_value::Num::from_i64(1000))?.trunc_i64();
    Ok(Duration::from_millis(ms.max(0) as u64).min(Duration::from_secs(100 * 365 * 86400)))
}
