//! Intrinsic functions.

use crate::code::{Entry, Ex, Fa, GRef, NameIr, VRef, F};
use crate::codes;
use crate::eval::{string, text};
use crate::job::Job;
use crate::refs::Loc;
use crate::lower::by_reference;
use crate::stop::{err, Stop, R};
use m_value::{func, subs, Val};

fn bytes(b: &[u8]) -> Val { Val::str(b) }

/// The arguments of one call, evaluated in turn.
struct Args<'a> { f: F, a: &'a [Fa] }
impl Args<'_> {
    fn given(&self, i: usize) -> bool { matches!(self.a.get(i), Some(Fa::E(_) | Fa::V(_))) }
    fn val(&mut self, j: &mut Job, i: usize) -> R<Val> {
        match self.a.get(i) {
            Some(Fa::E(e)) => match j.ex(e) {
                Err(x) if matches!(e, Ex::L(_)) && by_reference(self.f, i) => self.unset(j, i, x),
                r => r,
            },
            Some(Fa::V(v)) => { let l = j.locate(v)?; j.value(&l) }
            _ => Ok(Val::empty()),
        }
    }
    /// A variable without a value among the arguments taken by reference: errors in the later ones come first.
    #[cold]
    fn unset(&self, j: &mut Job, i: usize, x: Box<Stop>) -> R<Val> {
        for (k, a) in self.a.iter().enumerate().skip(i + 1) {
            if let Fa::E(e) = a { if !matches!(e, Ex::L(_)) || !by_reference(self.f, k) { j.ex(e)?; } }
        }
        Err(x)
    }
    fn opt(&mut self, j: &mut Job, i: usize) -> R<Option<Val>> { if self.given(i) { self.val(j, i).map(Some) } else { Ok(None) } }
    fn int(&mut self, j: &mut Job, i: usize, default: i64) -> R<i64> {
        match self.opt(j, i)? { Some(v) => Ok(v.int()?), None => Ok(default) }
    }
    /// The variable with one more argument after it. Subscripts that are plain variables are read after that argument.
    fn loc_then(&mut self, j: &mut Job) -> R<(Loc, Option<Val>)> {
        let easy = |s: &[Ex]| !s.is_empty() && s.iter().all(|e| matches!(e, Ex::L(_) | Ex::Lit(_)));
        let after = matches!(self.a.first(), Some(Fa::V(VRef::L(_, s) | VRef::G(GRef::Full { subs: s, .. }))) if easy(s));
        if after {
            let v = self.opt(j, 1)?;
            if let (F::Name, Some(v)) = (self.f, &v) { if v.int()? < 0 { return err(codes::FNNAMENEG) } }
            return Ok((self.loc(j, 0)?, v));
        }
        let l = self.loc(j, 0)?;
        Ok((l, self.opt(j, 1)?))
    }
    /// The variable that $DATA, $GET, $ORDER and $QUERY look for.
    fn locate(&mut self, j: &mut Job) -> R<Loc> { match self.a.first() { Some(Fa::V(v)) => j.locate_find(v), _ => err(codes::VAREXPECTED) } }
    fn loc(&mut self, j: &mut Job, i: usize) -> R<Loc> {
        match self.a.get(i) { Some(Fa::V(v)) => j.loc(v), _ => err(codes::VAREXPECTED) }
    }
}

impl Job {
    pub fn func(&mut self, f: F, args: &[Fa]) -> R<Val> {
        let mut a = Args { f, a: args };
        let a = &mut a;
        match f {
            F::Get => {
                if let [Fa::V(VRef::L(s, k))] = args {
                    if k.is_empty() { return Ok(self.vars.get(*s).and_then(|c| c.borrow().val.clone()).unwrap_or_else(Val::empty)) }
                }
                // A local is read before the default is evaluated, a global after it. But the global is made the last
                // reference first, so that one in the default stays the last.
                let l = a.locate(self)?;
                let early = if matches!(l, Loc::L(..)) { self.peek(&l)? } else { None };
                let default = a.opt(self, 1)?;
                if early.is_some() { return Ok(early.unwrap_or_else(Val::empty)) }
                let found = if matches!(l, Loc::L(..)) { None } else { self.peek(&l)? };
                Ok(found.or(default).unwrap_or_else(Val::empty))
            }
            F::Data | F::ZData => { let l = a.locate(self)?; Ok(Val::Int(self.data(&l)?)) }
            F::Order | F::Next | F::ZPrevious => self.order(f, a),
            F::Query => {
                let l = self.start_of(a)?;
                let back = direction(a.opt(self, 1)?)?;
                self.query(&l, back)
            }
            F::Name => {
                let (l, max) = a.loc_then(self)?;
                self.name_fn(l, match max { Some(m) => m.int()?, None => i64::MAX })
            }
            F::Increment | F::ZIncrement => self.increment(a),
            F::Piece | F::ZPiece => {
                let (s, d) = match a.val(self, 0).and_then(|s| Ok((s, a.val(self, 1)?))) { Ok(x) => x, Err(e) => return self.no_piece(a, e) };
                let from = a.int(self, 2, 1)?;
                let to = a.int(self, 3, from)?;
                Ok(bytes(func::piece(&text(&s), &text(&d), from, to)))
            }
            F::Extract | F::ZExtract | F::ZSubstr => {
                let s = a.val(self, 0)?;
                let from = a.int(self, 1, 1)?;
                let to = match f {
                    F::ZSubstr => match a.opt(self, 2)? { Some(n) => from.saturating_add(n.int()?).saturating_sub(1), None => i64::MAX },
                    _ => a.int(self, 2, from)?,
                };
                Ok(bytes(func::extract(&text(&s), from, to)))
            }
            F::Length | F::ZLength => {
                let s = a.val(self, 0)?;
                Ok(Val::Int(match a.opt(self, 1)? { Some(d) => func::pieces(&text(&s), &text(&d)), None => text(&s).len() as i64 }))
            }
            F::ZWidth => { let s = a.val(self, 0)?; Ok(Val::Int(text(&s).iter().filter(|c| (32..127).contains(*c) || **c >= 160).count() as i64)) }
            F::Ascii | F::ZAscii => {
                let s = a.val(self, 0)?;
                let n = a.int(self, 1, 1)?;
                Ok(Val::Int(func::ascii(&text(&s), n)))
            }
            F::Char | F::ZChar => {
                let mut v = Vec::with_capacity(args.len());
                for i in 0..args.len() { v.push(a.int(self, i, -1)?) }
                Ok(bytes(&func::chars(&v)))
            }
            F::Find | F::ZFind => {
                let (s, w) = (a.val(self, 0)?, a.val(self, 1)?);
                let n = a.int(self, 2, 1)?;
                Ok(Val::Int(func::find(&text(&s), &text(&w), n)))
            }
            F::Fnumber => {
                let (v, fmt) = (a.val(self, 0)?, a.val(self, 1)?);
                let d = match a.opt(self, 2)? { Some(d) => Some(d.int()?), None => None };
                string(func::fnumber(&v, &text(&fmt), d)?)
            }
            F::Justify | F::ZJustify => {
                let v = match a.val(self, 0) { Ok(v) => v, Err(e) => return self.no_number(a, e) };
                let w = a.int(self, 1, 0)?;
                let d = match a.opt(self, 2)? { Some(d) => Some(d.int()?), None => None };
                if w > crate::eval::MAX_STRING as i64 { return err(codes::MAXSTRLEN) }
                string(func::justify(&v, w, d)?)
            }
            F::Reverse => { let s = a.val(self, 0)?; Ok(bytes(&func::reverse(&text(&s)))) }
            F::Translate | F::ZTranslate => {
                let (s, from, to) = (a.val(self, 0)?, a.val(self, 1)?, a.val(self, 2)?);
                Ok(bytes(&func::translate(&text(&s), &text(&from), &text(&to))))
            }
            F::Qlength => { let s = a.val(self, 0)?; Ok(Val::Int(func::qlength(&text(&s))?)) }
            F::Qsubscript => {
                let s = a.val(self, 0)?;
                let n = a.int(self, 1, 0)?;
                Ok(bytes(&func::qsubscript(&text(&s), n)?))
            }
            F::Random => {
                let n = a.int(self, 0, 0)?;
                if n < 1 { return err(codes::RANDARGNEG) }
                Ok(Val::Int((self.random() % n as u64) as i64))
            }
            F::Stack => {
                let n = a.int(self, 0, 0)?;
                let w = a.opt(self, 1)?;
                Ok(bytes(&self.stack_fn(n, w.as_ref().map(text).as_deref())?))
            }
            F::View => {
                let mut v = vec![];
                for i in 0..args.len() { v.push(a.val(self, i)?) }
                self.view_fn(&v)
            }
            _ => {
                let mut v: Vec<Option<Val>> = vec![];
                for i in 0..args.len() { v.push(a.opt(self, i)?) }
                self.zfunc(f, &v)
            }
        }
    }

    pub fn random(&mut self) -> u64 {
        // splitmix64
        self.rng = self.rng.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) >> 1
    }

    /// The variable of $ORDER and $QUERY. With a direction given, a subscript without a value is noticed even if the whole
    /// variable does not exist, and by $ORDER before the reference to a global is begun.
    fn start_of(&mut self, a: &mut Args) -> R<Loc> {
        let l = match a.a {
            [Fa::V(v @ VRef::L(..)), _] => self.loc(v)?,
            [Fa::V(v), _] if a.f != F::Query => self.loc_find(v)?,
            _ => return a.locate(self),
        };
        self.settle(l)
    }
    fn order(&mut self, f: F, a: &mut Args) -> R<Val> {
        if let [Fa::V(VRef::L(s, k))] = a.a {
            if let ([e], F::Order) = (&k[..], f) {
                match self.ex(e) {
                    Ok(v) => return Ok(self.vars.get(*s).and_then(|c| c.borrow().order(&v, false)).unwrap_or_else(Val::empty)),
                    Err(x) if !matches!(e, Ex::L(_)) => return Err(x),
                    Err(_) => {}
                }
            }
        }
        let l = self.start_of(a)?;
        let back = f == F::ZPrevious || direction(a.opt(self, 1)?)?;
        // $NEXT starts and ends with -1 instead of "".
        let old = f == F::Next;
        let start = |v: &Val| if old && matches!(v, Val::Int(-1)) { Val::empty() } else { v.clone() };
        let next = match &l {
            Loc::L(s, k) => match k.split_last() {
                None => self.vars.order_name(m_parse::sym_bytes(*s), back).map(|s| bytes(m_parse::sym_bytes(s))),
                Some((last, up)) => self.vars.get(*s).and_then(|c| c.borrow().at(up).and_then(|n| n.order(&start(last), back))),
            },
            Loc::G(g) if g.key.is_empty() => self.store.order_name(self.id, &g.name, back)?.map(|n| bytes(&[b"^", &n[..]].concat())),
            Loc::G(g) => {
                let mut last = &g.key[g.last..];
                if last == self.eng.empty_key.as_slice() { last = &[] }
                if old && matches!(subs::decode_one(last).0, Val::Int(-1)) { last = &[] }
                let mut next = self.store.order(self.id, &g.name, &g.key[..g.last], last, back)?;
                if next.as_deref() == Some(self.eng.empty_key.as_slice()) {
                    next = if back { None } else { self.store.order(self.id, &g.name, &g.key[..g.last], &self.eng.empty_key, back)? };
                }
                next.map(|k| subs::decode_one(&k).0)
            }
            Loc::S(n, k) => self.ssvn_order(n, k, back)?,
            Loc::Naked(_) => None,
        };
        Ok(next.unwrap_or_else(|| if old { Val::Int(-1) } else { Val::empty() }))
    }

    fn query(&mut self, l: &Loc, back: bool) -> R<Val> {
        let next = match l {
            Loc::L(s, k) => self.vars.get(*s).and_then(|c| {
                let n = c.borrow();
                match n.query(k, back) {
                    // Going back ends at the unsubscripted node.
                    None if back && !k.is_empty() && n.val.is_some() => Some(vec![]),
                    x => x,
                }
            }).map(|k| subs::format_name(m_parse::sym_bytes(*s), &k)),
            Loc::G(g) => {
                let mut key = g.key.clone();
                // "" as the last subscript stands before (or after) everything on its level.
                if !back && g.key[g.last..] == self.eng.empty_key[..] { key.truncate(g.last); }
                self.store.query(self.id, &g.name, &key, back)?.map(|(k, _)| crate::refs::global_name(&g.name, &k))
            }
            Loc::S(..) | Loc::Naked(_) => return err(codes::UNIMPLOP),
        };
        Ok(next.map_or_else(Val::empty, |n| bytes(&n)))
    }

    /// $INCREMENT failed on a variable without a value: that shows when the node is used, so the node is the last reference.
    #[cold]
    fn no_step(&mut self, a: &Args, e: Box<Stop>) -> Box<Stop> {
        let Some(Fa::V(v)) = a.a.first() else { return e };
        if !matches!(a.a.get(1), Some(Fa::E(x)) if crate::refs::unread_ex(x, &e)) { return self.half(v, e) }
        match self.locate(v) { Err(x) => x, Ok(_) => e }
    }
    fn name_fn(&mut self, l: Loc, max: i64) -> R<Val> {
        if max < 0 { return err(codes::FNNAMENEG) }
        // A naked reference is resolved, but $NAME is no reference: the naked indicator stays.
        let l = self.resolve(l);
        let max = max as usize;
        let l = match l? {
            Loc::L(s, mut k) => { k.truncate(max); Loc::L(s, k) }
            Loc::S(s, mut k) => { k.truncate(max); Loc::S(s, k) }
            Loc::G(mut g) => {
                let all = crate::refs::decode(&g.key);
                if all.len() > max { g.key = subs::encode(&all[..max]) }
                Loc::G(g)
            }
            l => l,
        };
        Ok(bytes(&self.name_of(&l)))
    }

    fn increment(&mut self, a: &mut Args) -> R<Val> {
        let (l, by) = match a.loc_then(self) { Ok(x) => x, Err(e) => return Err(self.no_step(a, e)) };
        let by = match by { Some(v) => crate::eval::plus(&v)?, None => Val::Int(1) };
        match self.settle(l)? {
            Loc::L(s, k) => {
                let old = self.vars.get(s).and_then(|c| c.borrow().at(&k).and_then(|n| n.val.clone())).unwrap_or(Val::Int(0));
                let new = crate::eval::add(&old, &by)?;
                self.vars.make(s).borrow_mut().make(&k).val = Some(new.clone());
                Ok(new)
            }
            Loc::G(g) => {
                self.check_null(&g, "$INCREMENT()")?;
                let mut failed = None;
                let new = self.store.update(self.id, &g.name, &g.key, &mut |old| {
                    let was = old.map_or(Val::Int(0), |b| crate::refs::stored(b.to_vec()));
                    match crate::eval::add(&was, &by) {
                        Ok(v) => text(&v).to_vec(),
                        Err(e) => { failed = Some(e); old.unwrap_or(b"0").to_vec() }
                    }
                })?;
                match failed { Some(e) => Err(e), None => Ok(crate::refs::stored(new)) }
            }
            _ => err(codes::VAREXPECTED),
        }
    }

    /// $PIECE with a string or delimiter that has no value: with a range that cannot match, nobody looks at them.
    #[cold]
    fn no_piece(&mut self, a: &mut Args, e: Box<Stop>) -> R<Val> {
        let plain = a.a.iter().take(2).any(|x| matches!(x, Fa::E(x) if crate::refs::unread_ex(x, &e)));
        if !plain || a.a.iter().any(|x| matches!(x, Fa::E(x) if crate::lower::changes(x))) { return Err(e) }
        let from = a.int(self, 2, 1)?;
        let to = a.int(self, 3, from)?;
        // The short form with a one-character literal delimiter always reads the string.
        let short = !a.given(3) && matches!(a.a.get(1), Some(Fa::E(Ex::Lit(d))) if text(d).len() == 1);
        if from > to || (to < 1 && !short) { Ok(Val::empty()) } else { Err(e) }
    }
    /// $JUSTIFY checks its third argument before it reads the first.
    #[cold]
    fn no_number(&mut self, a: &mut Args, e: Box<Stop>) -> R<Val> {
        if !matches!(a.a.first(), Some(Fa::E(x)) if crate::refs::unread_ex(x, &e)) { return Err(e) }
        match a.a.get(2) { Some(Fa::E(x)) if !crate::lower::changes(x) && self.ex(x)?.int()? < 0 => err(codes::JUSTFRACT), _ => Err(e) }
    }

    // ---- $TEXT ----

    pub fn text_fn(&mut self, e: &Entry) -> R<Val> {
        if let (NameIr::Ind(x), None, NameIr::None) = (&e.label, &e.off, &e.rtn) {
            let t = self.ex(x)?;
            let e = crate::lower::entry(&m_parse::parse_entryref(&text(&t))?);
            return self.text_plain(&e);
        }
        self.text_plain(e)
    }
    fn text_plain(&mut self, e: &Entry) -> R<Val> {
        let label = self.name_text(&e.label)?;
        let off = match &e.off { Some(x) => Some(self.ex(x)?.int()?), None => None };
        let name = self.name_text(&e.rtn)?;
        if label.is_none() && off.is_some_and(|o| o < 0) {
            // Only an offset written as a number is an error.
            let fixed = matches!(&e.off, Some(Ex::Lit(_))) || matches!(&e.off, Some(Ex::Minus(x)) if matches!(**x, Ex::Lit(_)));
            return if fixed { err(codes::TEXTARG) } else { Ok(Val::empty()) };
        }
        let r = match name {
            None => self.current_routine(),
            // A routine that is not there has no text; that is no error.
            Some(n) => self.routine(m_parse::intern(&n)).ok(),
        };
        let Some(r) = r else { return Ok(Val::empty()) };
        let line = match &label {
            Some(l) => match r.labels.get(&m_parse::intern(l)) { Some(i) => *i as i64 + off.unwrap_or(0), None => return Ok(Val::empty()) },
            None => match off { Some(0) => return Ok(bytes(m_parse::sym_bytes(r.name))), Some(n) => n - 1, None => 0 },
        };
        let src = usize::try_from(line).ok().and_then(|i| r.src.get(i));
        Ok(src.map_or_else(Val::empty, |s| bytes(s)))
    }
}


fn direction(v: Option<Val>) -> R<bool> {
    match v {
        None => Ok(false),
        Some(Val::Int(1)) => Ok(false),
        Some(Val::Int(-1)) => Ok(true),
        Some(v) => match v.num()?.as_i64() { Some(1) => Ok(false), Some(-1) => Ok(true), _ => err(codes::ORDER2) },
    }
}

