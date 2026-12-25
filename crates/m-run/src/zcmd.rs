//! Z commands: ZWRITE, ZSHOW, ZLINK and the like, and VIEW.

use crate::code::{Ex, Fa, NameIr, ZwrIr};
use crate::codes;
use crate::eval::text;
use crate::job::{Job, Kind};
use crate::refs::{GLoc, Loc};
use crate::stop::{err, Fault, Stop, R};
use m_parse::Sym;
use m_value::pattern::Pattern;
use m_value::{subs, Val};
use std::rc::Rc;

/// What ZWRITE wants at one subscript position.
enum Want { Any, Is(Val), Like(Pattern), Range(Option<Val>, Option<Val>) }
impl Want {
    fn takes(&self, v: &Val) -> R<bool> {
        let after = |a: &Val, b: &Val| subs::sorts_after(a, b);
        Ok(match self {
            Want::Any => true,
            Want::Is(x) => x == v,
            Want::Like(p) => m_value::pattern::try_matches(p, &text(v))?,
            Want::Range(a, b) => a.as_ref().is_none_or(|a| !after(a, v)) && b.as_ref().is_none_or(|b| !after(v, b)),
        })
    }
}
/// The subscripts of a ZWRITE argument. `deeper`: also the nodes below, from `*` or a missing list.
struct Subs { want: Vec<Want>, deeper: bool }
impl Subs {
    fn all() -> Subs { Subs { want: vec![], deeper: true } }
    fn take(&self, k: &[Val]) -> R<bool> {
        if k.len() != self.want.len() && !(self.deeper && k.len() > self.want.len()) { return Ok(false) }
        for (w, v) in self.want.iter().zip(k) { if !w.takes(v)? { return Ok(false) } }
        Ok(true)
    }
    /// The leading subscripts that are fixed.
    fn fixed(&self) -> Vec<Val> { self.want.iter().map_while(|w| match w { Want::Is(v) => Some(v.clone()), _ => None }).collect() }
    /// One particular node, or a whole variable: those must exist.
    fn exact(&self) -> bool { self.want.iter().all(|w| matches!(w, Want::Is(_))) && (!self.deeper || self.want.is_empty()) }
}
enum Names { Is(Sym), Like(Pattern) }

/// `name=value`, as ZWRITE shows it.
pub fn zwr_line(name: &[u8], v: &Val) -> Vec<u8> {
    let mut o = name.to_vec();
    o.push(b'=');
    subs::push_literal(v, &mut o);
    o
}

/// Splits at `c` outside quotes and parentheses.
fn split(s: &[u8], c: u8) -> Vec<&[u8]> {
    let (mut out, mut from, mut deep, mut quoted) = (vec![], 0, 0, false);
    for (i, x) in s.iter().enumerate() {
        match x {
            b'"' => quoted = !quoted,
            _ if quoted => {}
            b'(' => deep += 1,
            b')' => deep -= 1,
            x if *x == c && deep == 0 => { out.push(&s[from..i]); from = i + 1 }
            _ => {}
        }
    }
    out.push(&s[from..]);
    out
}

impl Job {
    // ---- ZWRITE ----

    pub fn zwrite(&mut self, a: &[ZwrIr]) -> R<()> {
        for a in a {
            let mut out = vec![];
            // ZWRITE is no global reference: $REFERENCE stays.
            let before = self.naked.clone();
            let r = self.zwr_arg(a, &mut out);
            self.naked = before;
            for l in out { self.dev.line(&l)? }
            r?;
        }
        Ok(())
    }
    fn lines_out(&mut self, lines: Vec<Vec<u8>>) -> R<()> {
        for l in lines {
            self.dev.write(&l)?;
            self.dev.newline()?;
        }
        Ok(())
    }
    fn zwr_arg(&mut self, a: &ZwrIr, out: &mut Vec<Vec<u8>>) -> R<()> {
        match a {
            ZwrIr::All => { self.zwr_locals(out); Ok(()) }
            ZwrIr::Var(v) => {
                let l = self.locate(v)?;
                match l {
                    Loc::L(s, k) => self.zwr_local(&Names::Is(s), &exactly(k), out),
                    Loc::G(g) => { let k = crate::refs::decode(&g.key); self.zwr_global(&g.name, &exactly(k), out) }
                    _ => err(codes::VAREXPECTED),
                }
            }
            ZwrIr::Pattern(t) => self.zwr_text(t, out),
            ZwrIr::Ind(e) => {
                let v = self.ex(e)?;
                let t = text(&v).to_vec();
                for a in split(&t, b',') { self.zwr_text(a, out)? }
                Ok(())
            }
        }
    }
    fn zwr_text(&mut self, t: &[u8], out: &mut Vec<Vec<u8>>) -> R<()> {
        if let Some(n) = t.strip_prefix(b"$") {
            let m_parse::Expr::Special(full) = m_parse::parse_expr(&[b"$", n].concat())? else { return err(codes::SVNEXPECTED) };
            let Some(sv) = crate::code::Sv::by_name(full) else { return err(codes::INVSVN) };
            let v = self.special(sv)?;
            out.push(zwr_line(format!("${full}").as_bytes(), &v));
            return Ok(());
        }
        let global = t.first() == Some(&b'^');
        let rest = &t[global as usize..];
        let open = split_name(rest);
        let (name, subs) = (&rest[..open], &rest[open..]);
        let subs = match subs {
            [] => Subs::all(),
            [b'(', inner @ .., b')'] => self.zwr_subs(inner)?,
            _ => return err(codes::RPARENMISSING),
        };
        if global && name.is_empty() {
            let Some(n) = self.naked.clone().filter(|n| !n.key.is_empty()) else { return err(codes::GVNAKED) };
            let mut want: Vec<Want> = crate::refs::decode(&n.key[..n.last]).into_iter().map(Want::Is).collect();
            want.extend(subs.want);
            return self.zwr_global(&n.name, &Subs { want, deeper: subs.deeper }, out);
        }
        if let Some(p) = name.strip_prefix(b"?") {
            let p = m_parse::parse_pattern_text(p)?;
            if !global { return self.zwr_local(&Names::Like(p), &subs, out) }
            let mut at = vec![];
            while let Some(n) = self.store.order_name(self.id, &at, false)? {
                if m_value::pattern::try_matches(&p, &n)? { self.zwr_global(&n, &subs, out)? }
                at = n;
            }
            return Ok(());
        }
        // Only a plain name is left, or something that is no variable at all.
        let probe = m_parse::parse_var(name)?;
        match (&probe, global) {
            (m_parse::Var::L(l), false) => self.zwr_local(&Names::Is(l.name), &subs, out),
            (m_parse::Var::L(l), true) => self.zwr_global(m_parse::sym_bytes(l.name), &subs, out),
            _ => err(codes::VAREXPECTED),
        }
    }
    fn zwr_subs(&mut self, t: &[u8]) -> R<Subs> {
        let mut s = Subs { want: vec![], deeper: false };
        for p in split(t, b',') {
            if s.deeper { return err(codes::RPARENMISSING) }
            if let Some(p) = p.strip_prefix(b"?") { s.want.push(Want::Like(m_parse::parse_pattern_text(p)?)); continue }
            match split(p, b':')[..] {
                [b""] => s.want.push(Want::Any),
                [b"*"] => s.deeper = true,
                [e] => { let v = self.expr_now(e)?; s.want.push(Want::Is(v)) }
                [a, b] => {
                    let a = if a.is_empty() { None } else { Some(self.expr_now(a)?) };
                    let b = if b.is_empty() { None } else { Some(self.expr_now(b)?) };
                    s.want.push(Want::Range(a, b));
                }
                _ => return err(codes::RPARENMISSING),
            }
        }
        Ok(s)
    }
    fn expr_now(&mut self, t: &[u8]) -> R<Val> { let e = crate::lower::expr(&m_parse::parse_expr(t)?); self.ex(&e) }

    fn zwr_locals(&mut self, out: &mut Vec<Vec<u8>>) {
        for s in self.vars.names() { let _ = self.zwr_tree(s, &Subs::all(), out); }
    }
    fn zwr_local(&mut self, names: &Names, s: &Subs, out: &mut Vec<Vec<u8>>) -> R<()> {
        match names {
            Names::Is(n) => {
                if s.exact() {
                    let k = s.fixed();
                    let there = self.vars.get(*n).is_some_and(|c| c.borrow().at(&k).is_some_and(|x| if s.deeper { x.defined() } else { x.val.is_some() }));
                    if !there { return Err(self.undef_local(*n, if self.vars.defined(*n) { &k } else { &[] })) }
                } else if !self.vars.defined(*n) && !s.want.is_empty() && s.deeper && s.fixed().len() == s.want.len() {
                    return Err(self.undef_local(*n, &[]));
                }
                self.zwr_tree(*n, s, out)?;
            }
            Names::Like(p) => {
                for n in self.vars.names() { if m_value::pattern::try_matches(p, m_parse::sym_bytes(n))? { self.zwr_tree(n, s, out)? } }
            }
        }
        Ok(())
    }
    /// One variable. Names for the same variable (from by-reference arguments) show it once, the others as `*B=A`.
    fn zwr_tree(&mut self, n: Sym, s: &Subs, out: &mut Vec<Vec<u8>>) -> R<()> {
        let Some(cell) = self.vars.get(n).cloned() else { return Ok(()) };
        let name = m_parse::sym_bytes(n);
        let same: Vec<Sym> = if Rc::strong_count(&cell) < 3 { vec![] } else {
            self.vars.names().into_iter().filter(|x| self.vars.get(*x).is_some_and(|c| Rc::ptr_eq(c, &cell))).collect()
        };
        if same.len() > 1 && same[0] != n {
            out.push([b"*", name, b"=", m_parse::sym_bytes(same[0])].concat());
            return Ok(());
        }
        // One count is the name, one is `cell` here.
        let shared = Rc::strong_count(&cell) > 2;
        let node = cell.borrow();
        let fixed = s.fixed();
        let Some(top) = node.at(&fixed) else { return Ok(()) };
        let mut path = fixed;
        let mut bad = Ok(());
        top.walk(&mut path, &mut |k, v| {
            let take = match s.take(k) { Ok(t) => t, Err(e) => { bad = Err(e); return false } };
            if take {
                let mut l = zwr_line(&subs::format_name(name, k), v);
                if k.is_empty() && shared { l.extend_from_slice(b" ;*") }
                out.push(l);
            }
            true
        });
        bad
    }
    fn zwr_global(&mut self, name: &[u8], s: &Subs, out: &mut Vec<Vec<u8>>) -> R<()> {
        let fixed = s.fixed();
        let mut g = GLoc::new(Rc::from(name));
        for v in &fixed { g.push(v) }
        self.settle(Loc::G(g.clone()))?;
        let mut some = false;
        self.each_raw(&g, |k, v| {
            let mut path = fixed.clone();
            path.extend(crate::refs::decode(k));
            if s.take(&path)? {
                some = true;
                out.push(zwr_line(&subs::format_name(&[b"^", name].concat(), &path), &crate::refs::stored(v)));
            }
            Ok(())
        })?;
        if some { return Ok(()) }
        if self.store.data(self.id, name, &[])? == 0 { return Err(Fault::with(codes::GVUNDEF, [b"^", name].concat())) }
        if s.exact() { return Err(self.undef_global()) }
        Ok(())
    }

    // ---- ZSHOW ----

    fn zshow(&mut self, a: &[Fa]) -> R<()> {
        let what = match a.first() { Some(x) => self.zargs(std::slice::from_ref(x))?.pop().flatten(), None => None }.unwrap_or_else(|| Val::str(b"S"));
        let to = match a.get(1) { Some(Fa::V(v)) => Some(self.locate(v)?), Some(Fa::E(_)) => return err(codes::VAREXPECTED), _ => None };
        let mut codes_: Vec<u8> = text(&what).to_ascii_uppercase();
        if codes_.contains(&b'*') { codes_ = b"VIBADLGR".to_vec() }
        for (i, c) in codes_.iter().enumerate() {
            if codes_[..i].contains(c) { continue }
            // "T" is the counters of "G" and "L" without the locks.
            let parts: &[u8] = if *c == b'T' { b"GL" } else { std::slice::from_ref(c) };
            for part in parts {
                let mut lines = self.show_code(*part)?;
                if *c == b'T' { lines.truncate(1) }
                match &to {
                    None => for l in lines { self.dev.line(&l)? },
                    Some(to) => self.lines_to(to, *part, lines)?,
                }
            }
        }
        Ok(())
    }
    /// Into `to("V",1)`, `to("V",2)`, ...
    fn lines_to(&mut self, to: &Loc, code: u8, lines: Vec<Vec<u8>>) -> R<()> {
        let mut top = to.clone();
        push_sub(&mut top, Val::str(&[code]));
        self.kill(&top, false)?;
        // Counters have number 0.
        let from = if b"GL".contains(&code) { 0 } else { 1 };
        for (i, t) in (from..).zip(lines) {
            let mut l = top.clone();
            push_sub(&mut l, Val::Int(i));
            let l = self.settle(l)?;
            self.put(&l, Val::str(&t))?;
        }
        Ok(())
    }
    fn show_code(&mut self, c: u8) -> R<Vec<Vec<u8>>> {
        Ok(match c {
            b'V' => { let mut o = vec![]; self.zwr_locals(&mut o); o }
            b'I' => {
                let mut o = vec![];
                for n in SHOWN.split_whitespace() {
                    let Some(sv) = crate::code::Sv::by_name(n) else { continue };
                    let v = self.special(sv)?;
                    o.push(zwr_line(format!("${n}").as_bytes(), &v));
                }
                o
            }
            b'S' | b'R' => (0..self.frames.len()).rev().filter_map(|i| self.stack_lines(i)).flat_map(|l| l.split(|c| *c == b'\n').map(<[u8]>::to_vec).collect::<Vec<_>>()).collect(),
            b'D' => self.dev.show(),
            b'L' => self.show_locks(),
            b'G' => vec![[&b"GLD:*,REG:*"[..], &COUNTERS.split(' ').flat_map(|c| format!(",{c}:0").into_bytes()).collect::<Vec<u8>>()].concat()],
            b'A' | b'B' | b'C' => vec![],
            _ => return err(codes::ZSHOWBADFUNC),
        })
    }
    pub fn show_all(&mut self) -> R<Vec<Vec<u8>>> {
        let mut o = vec![];
        for c in *b"SVIDLG" { o.extend(self.show_code(c)?) }
        Ok(o)
    }
    fn stack_lines(&self, i: usize) -> Option<Vec<u8>> {
        let f = &self.frames[i];
        let mut o = match f.kind {
            _ if f.rtn.is_some() => self.line_place(i),
            Kind::Direct => b"+1^GTM$DMOD".to_vec(),
            Kind::Xec => b"        Indirection".to_vec(),
            _ => return None,
        };
        if f.in_trap { o.extend(b"    ($ZTRAP)") }
        for n in 0..self.prompts(i) {
            if f.in_trap || n > 0 { o.push(b'\n') }
            o.extend(b"    (Direct mode) ");
        }
        Some(o)
    }
    fn show_locks(&self) -> Vec<Vec<u8>> {
        let mut o = vec![format!("MLG:{},MLT:{}", self.lock_stats.0, self.lock_stats.1).into_bytes()];
        for l in self.locks.iter().rev() {
            let n = crate::refs::lock_text(&l.name);
            if l.z { o.push([b"ZAL ", &n[..]].concat()) }
            if l.count > 0 { o.push([b"LOCK ", &n[..], format!(" LEVEL={}", l.count).as_bytes()].concat()) }
        }
        o
    }

    // ---- the others ----

    pub fn zcommand(&mut self, name: &str, a: &[Fa]) -> R<()> {
        if name == "ZSHOW" { return self.zshow(a) }
        if name == "ZPRINT" { return self.zprint(a) }
        let v = self.zargs(a)?;
        let first = v.first().and_then(Option::as_ref);
        match name {
            "ZCONTINUE" => self.zcontinue(),
            "ZHALT" => {
                let n = match first { Some(v) => v.int()?, None => 0 };
                Err(Box::new(Stop::Exit(n as i32)))
            }
            "ZLINK" => self.zlink(first, v.get(1).and_then(Option::as_ref)),
            "ZSYSTEM" => self.zsystem(first),
            "ZMESSAGE" => self.zmessage(&v),
            // Tools for a person at the terminal: accepted, nothing to do.
            "ZCOMPILE" => { for v in v.iter().flatten() { self.zcompile(&text(v))? } Ok(()) }
            "ZEDIT" | "ZHELP" | "ZBREAK" | "ZSTEP" | "ZRUPDATE" | "ZTRIGGER" => Ok(()),
            _ => err(codes::UNIMPLOP),
        }
    }
    /// The source from one line to another, as it stands in the file.
    fn zprint(&mut self, a: &[Fa]) -> R<()> {
        let Some(Fa::E(Ex::Text(e))) = a.first() else {
            let Some(r) = self.current_routine() else { return Ok(()) };
            return self.lines_out(r.src.clone());
        };
        // Indirection may hold both ends.
        if let (NameIr::Ind(x), None, NameIr::None, 1) = (&e.label, &e.off, &e.rtn, a.len()) {
            let t = self.ex(x)?;
            let code = crate::lower::command(&m_parse::parse_args("ZPRINT", &text(&t))?);
            if let Some(crate::code::K::Z(_, a)) = code.first() {
                if !matches!(a.first(), Some(Fa::E(Ex::Text(e))) if matches!(e.label, NameIr::Ind(_))) { return self.zprint(a) }
            }
        }
        let r = match self.name_text(&e.rtn)? {
            None => self.current_routine(),
            Some(n) => Some(self.routine(m_parse::intern(&n))?),
        };
        let Some(r) = r else { return Ok(()) };
        let from = self.line_no(&r, e)?;
        let to = match a.get(1) { Some(Fa::E(Ex::Text(e))) => self.line_no(&r, e)?, _ => from };
        // Without a label and an offset, or with +0, all of it.
        let to = if a.len() == 1 && from == 0 { i64::MAX } else { to };
        let lines = self.raw_lines(&r).into_iter().zip(1..).filter(|(_, i)| from <= *i && *i <= to).map(|(l, _)| l).collect();
        self.lines_out(lines)
    }
    /// The lines with the tabs that $TEXT turns into blanks, if the file is still the one that was linked.
    fn raw_lines(&self, r: &crate::code::Rtn) -> Vec<Vec<u8>> {
        let same = |raw: &[u8], l: &[u8]| raw.len() == l.len() && raw.iter().zip(l).all(|(a, b)| a == b || (*a == b'\t' && *b == b' '));
        let file = self.source(m_parse::sym_bytes(r.name), &self.sv.dirs).map(|x| x.1);
        let raw: Vec<&[u8]> = file.as_deref().map_or(vec![], |f| f.split(|c| *c == b'\n').collect());
        r.src.iter().enumerate().map(|(i, l)| match raw.get(i) { Some(x) if same(x, l) => x.to_vec(), _ => l.clone() }).collect()
    }
    /// The number of the line, counted from 1.
    fn line_no(&mut self, r: &crate::code::Rtn, e: &crate::code::Entry) -> R<i64> {
        let off = match &e.off { Some(x) => self.ex(x)?.int()?, None => 0 };
        Ok(match self.name_text(&e.label)? {
            Some(l) => match r.labels.get(&m_parse::intern(&l)) { Some(i) => (*i as i64 + 1).saturating_add(off), None => return err(codes::ZPRTLABNOTFND) },
            None => off,
        })
    }
    fn zargs(&mut self, a: &[Fa]) -> R<Vec<Option<Val>>> {
        let mut out = vec![];
        for x in a {
            out.push(match x {
                Fa::Omit => None,
                Fa::E(e) => Some(self.ex(e)?),
                Fa::V(v) => { let l = self.locate(v)?; Some(self.value(&l)?) }
            });
        }
        Ok(out)
    }

    /// ZLINK: the routine is read again from its file. Levels that run the old version keep it. `options` are the compiler's,
    /// and count more than those in $ZCOMPILE.
    pub fn zlink(&mut self, v: Option<&Val>, options: Option<&Val>) -> R<()> {
        let given = match v { Some(v) => text(v).to_vec(), None => self.sv.zsource.clone() };
        let file = given.rsplit(|c| *c == b'/').next().unwrap_or(b"").to_vec();
        let base = match file.iter().rposition(|c| *c == b'.') { Some(i) => file[..i].to_vec(), None => file.clone() };
        let name: Vec<u8> = base.iter().enumerate().map(|(i, c)| if i == 0 && *c == b'_' { b'%' } else { *c }).collect();
        let dirs = match given.len() - file.len() {
            0 => self.sv.dirs.clone(),
            n => vec![crate::svn::text_path(&given[..n])],
        };
        let Some((file, src)) = self.source(&name, &dirs) else { return Err(crate::svn::not_found(&name)) };
        let sym = m_parse::intern(&name);
        if !self.sv.relink && self.frames.iter().any(|f| f.rtn.as_ref().is_some_and(|r| r.name == sym)) {
            return Err(Fault::with(codes::LOADRUNNING, name));
        }
        self.sv.zsource = given;
        let usual = self.sv.zcompile.clone();
        if let Some(o) = options { self.sv.zcompile = [&usual[..], b" ", &text(o)].concat() }
        let done = self.link(sym, &src, file.as_deref());
        self.sv.zcompile = usual;
        done.map(|_| ())
    }

    fn zmessage(&mut self, v: &[Option<Val>]) -> R<()> {
        let n = match v.first() { Some(Some(n)) => n.int()?, _ => 0 };
        let args = v.iter().skip(1).map(|v| v.as_ref().map_or(vec![], |v| text(v).to_vec())).collect::<Vec<_>>();
        match u32::try_from(n).ok().and_then(m_value::err::by_num) {
            Some(c) => Err(Fault::args(c, args)),
            None if crate::dev::codes::system(n).is_some() => err(crate::dev::codes::system(n).expect("just asked")),
            None => Err(Fault::with(m_value::Code { name: "UNKNOWN", num: n as u32, m: 0, text: "Unknown system error {}" }, n.to_string())),
        }
    }

    fn zsystem(&mut self, v: Option<&Val>) -> R<()> {
        let line = v.map_or(vec![], |v| text(v).to_vec());
        self.sv.zsystem = self.dev.system(&line)?;
        self.must_end()
    }

    // ---- VIEW ----

    /// Most VIEW keywords tune YottaDB's own machinery and mean nothing here.
    pub fn view(&mut self, v: &[Val]) -> R<()> {
        let word = v.first().map(|v| text(v).to_ascii_uppercase()).unwrap_or_default();
        match &word[..] {
            b"UNDEF" => self.sv.noundef = false,
            b"NOUNDEF" => self.sv.noundef = true,
            b"LINK" => self.sv.relink = v.get(1).is_some_and(|v| text(v).eq_ignore_ascii_case(b"RECURSIVE")),
            w if KNOWN_VIEW.split_whitespace().any(|k| k.as_bytes() == w) => {}
            _ => return Err(Fault::with(codes::VIEWNOTFOUND, word)),
        }
        Ok(())
    }
    pub fn view_fn(&mut self, v: &[Val]) -> R<Val> {
        let word = v.first().map(|v| text(v).to_ascii_uppercase()).unwrap_or_default();
        let arg = v.get(1).map(|v| text(v).to_vec());
        let s = |b: &[u8]| Ok(Val::str(b));
        match &word[..] {
            b"UNDEF" => Ok(Val::bool(!self.sv.noundef)),
            b"GVFIRST" => s(b"DEFAULT"),
            b"GVNEXT" | b"TRANSACTIONID" => s(b""),
            b"GVFILE" => s(&self.eng.database_name()),
            b"REGION" => match arg { Some(g) if g.first() == Some(&b'^') => s(b"DEFAULT"), _ => Err(Fault::with(codes::NOTGBL, arg.unwrap_or_default())) },
            b"RTNNEXT" => {
                let from = arg.unwrap_or_default();
                let next = self.rtns.keys().map(|r| m_parse::sym_bytes(*r)).filter(|n| *n > &from[..]).min();
                s(next.unwrap_or(b""))
            }
            // Not one of YottaDB's: how many programs and jobs have the database open, for our %PEEKBYNAME.
            b"JOBCOUNT" => Ok(Val::Int(crate::engine::lock(&self.eng.jobs).len() as i64)),
            b"PATCODE" => s(b"M"),
            b"FULL_BOOLEAN" => s(b"GT.M Boolean short-circuit"),
            b"LVNULLSUBS" | b"LABELS" => Ok(Val::Int(1)),
            b"JOBPID" | b"NOISOLATION" | b"STATSHARE" | b"BADCHAR" | b"FULL_BOOLWARN" | b"ZDEFER" => Ok(Val::Int(0)),
            _ => Err(Fault::with(codes::VIEWNOTFOUND, word)),
        }
    }
}

const KNOWN_VIEW: &str = "BADCHAR NOBADCHAR BREAKMSG DBFLUSH DBSYNC DBTIMER DMTERM NODMTERM EPOCH FLUSH FULL_BOOLEAN NOFULL_BOOLEAN \
    FULL_BOOLWARN GDSCERT GVDUPSETNOOP GVSRESET JNLFLUSH JNLWAIT JOBPID LABELS LINK LOGNONTP LOGTPRESTART LVNULLSUBS NOLVNULLSUBS \
    NEVERLVNULLSUBS NOISOLATION NOLOGNONTP NOLOGTPRESTART PATCODE PATLOAD POOLLIMIT RCTLDUMP RESETGVSTATS STATSHARE NOSTATSHARE \
    STP_GCOL TRACE ZDATE_FORM";
/// Special variables in the order of ZSHOW "I".
/// What ZSHOW "G" counts. We count none of it.
const COUNTERS: &str = "SET KIL GET DTA ORD ZPR QRY LKS LKF CTN DRD DWT NTW NTR NBW NBR NR0 NR1 NR2 NR3 TTW TTR TRB TBW TBR TR0 TR1 TR2 TR3 TR4 \
    TC0 TC1 TC2 TC3 TC4 ZTR DFL DFS JFL JFS JBB JFB JFW JRL JRP JRE JRI JRO JEX DEX CAT CFE CFS CFT CQS CQT CYS CYT BTD WFR BUS BTS STG KTG ZTG \
    DEXA GLB JNL MLK PRC TRX ZAD JOPA AFRA BREA MLBA TRGA WRL PRG WFL WHE";
const SHOWN: &str = "DEVICE ECODE ESTACK ETRAP HOROLOG IO JOB KEY PRINCIPAL QUIT REFERENCE STACK STORAGE SYSTEM TEST TLEVEL TRESTART \
    X Y ZA ZALLOCSTOR ZAUDIT ZB ZCHSET ZCLOSE ZCMDLINE ZCOMPILE ZCSTATUS ZDATEFORM ZDIRECTORY ZEDITOR ZEOF ZERROR ZGBLDIR ZHOROLOG \
    ZICUVER ZININTERRUPT ZINTERRUPT ZIO ZJOB ZKEY ZLEVEL ZMALLOCLIM ZMAXTPTIME ZMLKHASH ZMODE ZONLNRLBK ZPATNUMERIC ZPIN ZPOSITION \
    ZPOUT ZPROMPT ZQUIT ZREALSTOR ZRELDATE ZROUTINES ZSOURCE ZSTATUS ZSTEP ZSTRPLLIM ZSYSTEM ZTIMEOUT ZTDATA ZTDELIM ZTEXIT ZTLEVEL \
    ZTNAME ZTOLDVAL ZTRAP ZTRIGGEROP ZTSLATE ZTUPDATE ZTVALUE ZTWORMHOLE ZUSEDSTOR ZUT ZVERSION ZYERROR ZYINTRSIG ZYJOBPARENT \
    ZYRELEASE ZYSQLNULL";

fn exactly(k: Vec<Val>) -> Subs { Subs { deeper: k.is_empty(), want: k.into_iter().map(Want::Is).collect() } }
fn push_sub(l: &mut Loc, v: Val) {
    match l {
        Loc::L(_, s) | Loc::Naked(s) | Loc::S(_, s) => s.push(v),
        Loc::G(g) => g.push(&v),
    }
}
/// Where the subscripts start: the first parenthesis that does not belong to a pattern's alternation.
fn split_name(s: &[u8]) -> usize {
    let mut quoted = false;
    for (i, c) in s.iter().enumerate() {
        match c {
            b'"' => quoted = !quoted,
            b'(' if !quoted && !(s[0] == b'?' && (s[i - 1].is_ascii_digit() || s[i - 1] == b'.')) => return i,
            _ => {}
        }
    }
    s.len()
}
