//! Special variables.

use crate::code::Sv;
use crate::codes;
use crate::engine::ZVERSION;
use crate::eval::{text, text_rc};
use crate::job::{Job, Save};
use crate::session::Session;
use crate::stop::{err, Fault, R};
use crate::time;
use m_value::Val;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Values that programs can set and that nothing else in the interpreter owns, and a job's switches.
pub struct Settings {
    pub zroutines: Vec<u8>,
    pub dirs: Vec<PathBuf>,
    pub zgbldir: Vec<u8>,
    pub zsource: Vec<u8>,
    pub zcompile: Vec<u8>,
    pub zcstatus: u32,
    /// JOB only looks whether the entry is there: what is wrong with the routine is for the new job to say.
    pub quiet: bool,
    /// The current error has been shown at a prompt already.
    pub told: bool,
    pub zinterrupt: Vec<u8>,
    pub zstep: Vec<u8>,
    pub ztexit: Vec<u8>,
    pub prompt: Vec<u8>,
    pub system: Vec<u8>,
    pub cmdline: Vec<u8>,
    pub zdateform: i64,
    pub zmaxtptime: i64,
    pub zquit: bool,
    pub zstrpllim: i64,
    pub zmalloclim: i64,
    pub ztimeout: Vec<u8>,
    pub zsystem: i64,
    pub zjob: u32,
    pub in_interrupt: bool,
    pub parent: u32,
    pub interactive: bool,
    /// VIEW "NOUNDEF"
    pub noundef: bool,
    /// VIEW "LINK":"RECURSIVE": ZLINK may replace a routine that is running.
    pub relink: bool,
    pub ind_depth: u32,
    /// A key buffer to use again.
    pub spare: Vec<u8>,
    /// Early parts of the expressions being evaluated, see order.rs.
    pub slots: Vec<crate::order::Slot>,
    pub slot_base: usize,
    /// Files written by $ZJOBEXAM.
    pub dumps: u32,
}

impl Settings {
    pub fn new(e: &Session) -> Settings {
        let names: Vec<Vec<u8>> = e.dirs.iter().map(|d| path_text(d)).collect();
        let system = ["gtm_sysid", "ydb_sysid"].iter().find_map(|n| e.env.get(n)?.into_string().ok()).unwrap_or_else(|| "gtm_sysid".into());
        Settings {
            zroutines: names.join(&b' '), dirs: e.dirs.clone(), zgbldir: b"mumps.gld".to_vec(), zsource: vec![],
            zcompile: vec![], zcstatus: 1, quiet: false, told: false, zinterrupt: b"IF $ZJOBEXAM()".to_vec(), zstep: b"B".to_vec(), ztexit: vec![], prompt: e.prompt.clone(),
            system: format!("47,{system}").into_bytes(), cmdline: e.cmdline.clone(), zdateform: 0, zmaxtptime: 0, zquit: false,
            zstrpllim: 0, zmalloclim: 0, ztimeout: b"-1".to_vec(), zsystem: 0, zjob: 0, in_interrupt: false, parent: 0,
            interactive: true, noundef: false, relink: false, ind_depth: 0, spare: vec![], slots: vec![], slot_base: 0, dumps: 0,
        }
    }
}

/// Paths are shown with forward slashes, which Windows accepts as well.
pub fn path_text(p: &Path) -> Vec<u8> {
    let s = p.to_string_lossy();
    if cfg!(windows) { s.trim_start_matches(r"\\?\").replace('\\', "/").into_bytes() } else { s.into_owned().into_bytes() }
}
pub fn text_path(b: &[u8]) -> PathBuf { PathBuf::from(String::from_utf8_lossy(b).into_owned()) }

/// The source folders in a $ZROUTINES string: `obj(src src)`, `both`, `lib.so`.
pub fn source_dirs(z: &[u8]) -> Vec<PathBuf> {
    let z = String::from_utf8_lossy(z);
    let mut out = vec![];
    let mut rest = z.trim();
    while !rest.is_empty() {
        let end = rest.find([' ', '(']).unwrap_or(rest.len());
        let word = rest[..end].trim_end_matches('*');
        if rest[end..].starts_with('(') {
            let close = rest.find(')').unwrap_or(rest.len());
            out.extend(rest[end + 1..close].split_whitespace().map(PathBuf::from));
            rest = rest.get(close + 1..).unwrap_or("").trim_start();
        } else {
            if !word.is_empty() && !word.ends_with(".so") { out.push(PathBuf::from(word)) }
            rest = rest[end..].trim_start();
        }
    }
    out
}

fn s(b: &[u8]) -> Val { Val::str(b) }

impl Job {
    pub fn special(&mut self, v: Sv) -> R<Val> {
        let set = &self.sv;
        Ok(match v {
            Sv::Test => Val::bool(self.test),
            Sv::X => Val::from(self.dev.x()),
            Sv::Y => Val::from(self.dev.y()),
            Sv::Horolog => s(time::horolog().as_bytes()),
            Sv::ZHorolog => s(time::zhorolog().as_bytes()),
            Sv::ZUt => Val::from(time::zut()),
            Sv::Job => Val::Int(self.id as i64),
            Sv::Io => s(&self.dev.io()),
            Sv::Principal => s(&self.dev.principal()),
            Sv::ZIo => s(&self.dev.io()),
            Sv::Key | Sv::ZKey => s(&self.dev.key()),
            Sv::Device => s(&self.dev.device()),
            Sv::ZA => Val::Int(self.dev.za()),
            Sv::ZB => s(&self.dev.zb()),
            Sv::ZEof => Val::bool(self.dev.zeof()),
            Sv::ZPin => s(&self.dev.zpin().unwrap_or_else(|| self.dev.principal())),
            Sv::ZPout => s(&self.dev.zpout().unwrap_or_else(|| self.dev.principal())),
            Sv::Reference => s(&self.reference()),
            Sv::Quit => Val::bool(self.quit_wants_value()),
            Sv::Stack => Val::Int(self.level() as i64),
            Sv::ZLevel => Val::Int(self.frames.len() as i64),
            Sv::Estack => Val::Int(self.level() as i64 - self.estack as i64),
            Sv::Ecode => s(&self.ecode),
            Sv::Etrap => Val::Str(self.etrap.clone()),
            Sv::ZTrap => Val::Str(self.ztrap.clone()),
            Sv::ZStatus => s(&self.zstatus),
            Sv::ZError => Val::Str(self.zerror.clone()),
            Sv::ZYerror => Val::Str(self.zyerror.clone()),
            Sv::ZPosition => s(&self.place(self.level())),
            Sv::Tlevel => Val::Int(self.store.t_level(self.id) as i64),
            Sv::Trestart => Val::Int(self.tries as i64),
            Sv::Storage => Val::Int(2_147_483_647),
            Sv::System => s(&set.system),
            Sv::ZVersion => s(ZVERSION.as_bytes()),
            Sv::ZYrelease => s(b"mumps-rust 0.1"),
            Sv::ZChset | Sv::ZPatnumeric => s(b"M"),
            Sv::ZCmdline => s(&set.cmdline),
            Sv::ZDirectory => {
                let mut d = path_text(&self.dev.dir);
                if !d.ends_with(b"/") { d.push(b'/') }
                s(&d)
            }
            Sv::ZGbldir => s(&set.zgbldir),
            Sv::ZRoutines => s(&set.zroutines),
            Sv::ZSource => s(&set.zsource),
            Sv::ZCompile => s(&set.zcompile),
            Sv::ZInterrupt => s(&set.zinterrupt),
            Sv::ZIninterrupt => Val::bool(set.in_interrupt),
            Sv::ZStep => s(&set.zstep),
            Sv::ZTexit => s(&set.ztexit),
            Sv::ZPrompt => s(&set.prompt),
            Sv::ZDateform => Val::Int(set.zdateform),
            Sv::ZMaxtptime => Val::Int(set.zmaxtptime),
            Sv::ZQuit => Val::bool(set.zquit),
            Sv::ZStrpllim => Val::Int(set.zstrpllim),
            Sv::ZMalloclim => Val::Int(set.zmalloclim),
            Sv::ZTimeout => s(&set.ztimeout),
            Sv::ZSystem => Val::Int(set.zsystem),
            Sv::ZClose => Val::Int(self.dev.zclose()),
            Sv::ZJob => Val::Int(set.zjob as i64),
            Sv::ZYjobparent => Val::Int(set.parent as i64),
            Sv::ZMode => s(if set.interactive { b"INTERACTIVE" } else { b"OTHER" }),
            Sv::ZCstatus => Val::Int(set.zcstatus as i64),
            Sv::ZUsedstor | Sv::ZRealstor | Sv::ZAllocstor => Val::Int(1_000_000),
            Sv::ZAudit | Sv::ZEditor | Sv::ZMlkhash | Sv::ZOnlnrlbk | Sv::ZTlevel => Val::Int(0),
            Sv::ZIcuver | Sv::ZReldate | Sv::ZTcode | Sv::ZTdata | Sv::ZTdelim | Sv::ZTname | Sv::ZToldval | Sv::ZTriggerop
            | Sv::ZTslate | Sv::ZTupdate | Sv::ZTvalue | Sv::ZTwormhole | Sv::ZYintrsig | Sv::ZYsqlnull => Val::empty(),
        })
    }

    /// $QUIT: must a QUIT of the current level bring a value? An XECUTE or block inside a function answers for itself.
    fn quit_wants_value(&self) -> bool { self.frames.last().is_some_and(|f| f.kind == crate::job::Kind::Ext) }

    pub fn set_special(&mut self, v: Sv, x: &Val) -> R<()> {
        let t = text(x).to_vec();
        let set = &mut self.sv;
        match v {
            Sv::X => self.dev.set_x(x.int()?),
            Sv::Y => self.dev.set_y(x.int()?),
            Sv::Ecode => return self.set_ecode(&t),
            Sv::Etrap => return self.set_trap(false, x),
            Sv::ZTrap => return self.set_trap(true, x),
            Sv::Key => self.dev.set_key(&t),
            Sv::ZStatus => self.zstatus = t,
            Sv::ZError => self.zerror = text_rc(x),
            Sv::ZYerror => self.zyerror = text_rc(x),
            Sv::System => {
                let mut old = set.system.clone();
                old.truncate(old.iter().position(|c| *c == b',').map_or(0, |i| i + 1));
                set.system = if t.starts_with(b"47,") { t } else { [old, t].concat() };
            }
            Sv::ZCmdline => set.cmdline = t,
            Sv::ZDirectory => {
                let d = self.dev.dir.join(text_path(&t));
                match std::fs::canonicalize(&d) {
                    Ok(d) if d.is_dir() => self.dev.dir = d,
                    _ => return Err(Fault::with(codes::SETZDIR, t)),
                }
            }
            Sv::ZGbldir => set.zgbldir = if t.is_empty() { b"mumps.gld".to_vec() } else { t },
            Sv::ZRoutines => {
                let t = if t.is_empty() { b".".to_vec() } else { t };
                set.dirs = source_dirs(&t);
                set.zroutines = t;
            }
            Sv::ZSource => set.zsource = t,
            Sv::ZCompile => set.zcompile = t,
            Sv::ZInterrupt => set.zinterrupt = t,
            Sv::ZStep => set.zstep = t,
            Sv::ZTexit => set.ztexit = t,
            Sv::ZPrompt => set.prompt = t,
            Sv::ZDateform => set.zdateform = x.int()?,
            Sv::ZMaxtptime => set.zmaxtptime = x.int()?,
            Sv::ZQuit => set.zquit = x.truth()?,
            Sv::ZStrpllim => set.zstrpllim = x.int()?,
            Sv::ZMalloclim => set.zmalloclim = x.int()?,
            Sv::ZTimeout => set.ztimeout = t,
            _ => return err(codes::SVNOSET),
        }
        Ok(())
    }

    pub fn new_special(&mut self, v: Sv) -> R<()> {
        match v {
            Sv::Etrap => { self.new_trap(); if self.etrap.is_empty() { self.ztrap = std::rc::Rc::from(&b""[..]) } }
            Sv::ZTrap => { self.new_trap(); self.ztrap = std::rc::Rc::from(&b""[..]) }
            Sv::Estack => { self.saves.push(Save::Estack(self.estack)); self.estack = self.level() }
            Sv::Test => self.saves.push(Save::Test(self.test)),
            Sv::ZYerror => self.saves.push(Save::Zyerror(self.zyerror.clone())),
            Sv::ZGbldir => self.saves.push(Save::Zgbldir(self.sv.zgbldir.clone())),
            _ => return err(codes::SVNONEW),
        }
        Ok(())
    }

    // ---- routines ----

    /// The routine of that name, loaded when the job uses it for the first time.
    pub fn routine(&mut self, name: m_parse::Sym) -> R<std::rc::Rc<crate::code::Rtn>> {
        if let Some(r) = self.rtns.get(&name) { return Ok(r.clone()) }
        let text = m_parse::sym_bytes(name);
        let Some((file, src)) = self.source(text, &self.sv.dirs) else { return Err(not_found(text)) };
        self.link(name, &src, file.as_deref())
    }
    /// Relative folders start at $ZDIRECTORY.
    pub fn source(&self, name: &[u8], dirs: &[PathBuf]) -> Option<(Option<PathBuf>, Arc<[u8]>)> {
        let dirs: Vec<PathBuf> = dirs.iter().map(|d| self.dev.dir.join(d)).collect();
        self.eng.source(name, &dirs)
    }
    /// `file`: where the source came from, None for a built-in routine.
    pub fn link(&mut self, name: m_parse::Sym, src: &[u8], file: Option<&std::path::Path>) -> R<std::rc::Rc<crate::code::Rtn>> {
        let (r, found) = m_parse::check_routine(m_parse::sym_bytes(name), src);
        let r = std::rc::Rc::new(crate::lower::routine(r));
        if self.rtns.insert(name, r.clone()).is_some() { self.links += 1 }
        if let Some(f) = file { self.compiled(&found, src, f)? }
        Ok(r)
    }
}

pub fn not_found(name: &[u8]) -> Box<crate::stop::Stop> {
    let file = |ext: &str| [name.iter().map(|c| if *c == b'%' { b'_' } else { *c }).collect::<Vec<u8>>(), ext.into()].concat();
    let (m, o) = (m_value::MErr::with(codes::FILENOTFND, file(".m")), m_value::MErr::with(codes::FILENOTFND, file(".o")));
    let mut more = vec![b','];
    more.extend(crate::stop::message(&m, b'%'));
    more.push(b',');
    more.extend(crate::stop::message(&o, b'%'));
    Box::new(crate::stop::Stop::Err(Fault { e: m_value::MErr::with(codes::ZLINKFILE, name), more }))
}
