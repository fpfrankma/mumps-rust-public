//! Starting and ending jobs, direct mode, BREAK.

use crate::code::{Ex, K};
use crate::job::{Act, Job, Kind};
use crate::codes;
use crate::engine::Why;
use crate::stop::{message, Fault, Stop, R};
use std::rc::Rc;
use std::sync::atomic::Ordering::SeqCst;

/// The exit code when there is nothing to run.
const NOT_FOUND: i32 = 253;

/// `-run` with a label or an offset that the routine does not have.
fn not_there(entry: &[u8]) -> Box<Stop> {
    let (at, rtn) = entry.split_at(entry.iter().position(|c| *c == b'^').unwrap_or(entry.len()));
    let (label, off) = at.split_at(at.iter().position(|c| *c == b'+').unwrap_or(at.len()));
    let part = |b: &[u8], none: &[u8]| b.get(1..).filter(|b| !b.is_empty()).unwrap_or(none).to_vec();
    Fault::args(codes::RTNLABOFF, [label.to_vec(), part(off, b"0"), part(rtn, b"")])
}

impl Job {
    /// `-run`: starts at `label^routine` or `routine` and returns the exit code.
    pub fn run(&mut self, entry: &[u8]) -> i32 {
        let r = self.begin_run(entry);
        if let Err(s) = &r {
            if let Stop::Err(f) = &**s { let _ = self.dev.message(&crate::report::chained(&[&message(&f.e, b'%')[..], &f.more].concat())); }
            return NOT_FOUND;
        }
        let r = self.go(0);
        self.finish(r)
    }
    fn begin_run(&mut self, entry: &[u8]) -> R<()> {
        let text = if entry.contains(&b'^') { entry.to_vec() } else { [b"^", entry].concat() };
        let e = crate::lower::entry(&m_parse::parse_entryref(&text).map_err(|_| m_value::MErr::new(codes::RUNPARAMERR))?);
        self.push(Kind::Run, None, 0, 0)?;
        let (rtn, line) = self.find_entry(&e).map_err(|s| match &*s {
            Stop::Err(f) if [codes::LABELMISSING.num, codes::OFFSETINV.num].contains(&f.e.code.num) => not_there(&text),
            _ => s,
        })?;
        self.start_line(rtn, line);
        Ok(())
    }
    /// What the end of a job's outermost run means for its exit code. An error that the traps have let through ends the job
    /// without a word: the lower eight bits of its number are the exit code.
    pub fn finish(&mut self, r: R<()>) -> i32 {
        let _ = self.dev.flush();
        let Err(stop) = r else { return 0 };
        match &*stop {
            Stop::Exit(c) => *c,
            Stop::Err(f) => (f.e.code.num & 255) as i32,
            _ => (self.error & 255) as i32,
        }
    }
    /// Err if somebody has told this job to end. A job that is stopped says so, as YottaDB's does.
    pub fn must_end(&mut self) -> R<()> {
        const STOPPED: &[u8] = b"%YDB-F-FORCEDHALT, Image HALTed by MUPIP STOP";
        match self.halt.why() {
            None => Ok(()),
            Some(Why::Gone) => Err(Box::new(Stop::Exit(137))),
            Some(Why::Stopped) => { let _ = self.dev.message(STOPPED); Err(Box::new(Stop::Exit(241))) }
        }
    }
    /// Gives back everything the job holds.
    pub fn end(&mut self) {
        // Closing a PIPE can take seconds. Others need not wait for the locks of a job that was killed until then.
        if self.halt.why().is_some() { self.let_all_go() }
        self.dev.close_all();
        self.let_all_go();
    }
    fn let_all_go(&mut self) {
        self.store.end_job(self.id);
        self.eng.locks.release_all(self.id);
    }

    // ---- the prompt ----
    //
    // Direct mode is not a level of its own: it is something the frame that is on top does. A prompt is an action in that
    // frame (`acts`), which reads a line, puts it on top of itself and is there again when the line is done. BREAK and Ctrl-C
    // put one into whatever frame they happen in; ZCONTINUE takes the innermost one away.

    /// Direct mode until HALT or the end of the input.
    pub fn direct(&mut self) -> R<()> {
        self.push(Kind::Direct, None, 0, 0)?;
        self.ask();
        self.go(0)
    }
    /// Puts a prompt into the top frame.
    fn ask(&mut self) {
        self.acts.push(prompt_act());
        self.top().prompted = true;
    }
    fn is_prompt(a: &Act) -> bool { matches!(*a.code, [K::Prompt]) }
    /// Where the innermost prompt of the top frame is.
    fn innermost(&self) -> Option<usize> {
        let from = self.frames.last().filter(|f| f.prompted)?.acts;
        self.acts[from..].iter().rposition(Self::is_prompt).map(|i| from + i)
    }
    fn outermost(&self) -> Option<usize> {
        let from = self.frames.last().filter(|f| f.prompted)?.acts;
        self.acts[from..].iter().position(Self::is_prompt).map(|i| from + i)
    }
    /// How many prompts frame `i` has.
    pub fn prompts(&self, i: usize) -> usize {
        let f = &self.frames[i];
        let to = self.frames.get(i + 1).map_or(self.acts.len(), |n| n.acts);
        if f.prompted { self.acts[f.acts..to].iter().filter(|a| Self::is_prompt(a)).count() } else { 0 }
    }
    /// From here on the actions of the top frame belong to the line that is being run: a QUIT does not see a FOR below.
    pub fn floor(&self) -> usize { self.innermost().map_or_else(|| self.frames.last().map_or(0, |f| f.acts), |i| i + 1) }
    /// Takes prompt `i` away with all that is above it.
    fn drop_prompt(&mut self, i: usize) {
        self.acts.truncate(i);
        let from = self.top().acts;
        self.top().prompted = self.acts[from..].iter().any(Self::is_prompt);
    }

    /// The action of a prompt: reads a line and starts it.
    pub fn prompt(&mut self) -> R<()> {
        self.must_end()?;
        self.sv.ind_depth = 0;
        let Some(line) = self.next_command()? else { return Err(Box::new(Stop::Exit(0))) };
        match self.compile(&Rc::from(&line[..])) {
            Ok(code) => self.acts.push(Act { code, pc: 0, lp: None }),
            Err(s) => match *s {
                Stop::Err(f) => {
                    let mut t = message(&f.e, b'%');
                    if let Some(at) = wrong_at(&line) { t.extend([b"\n", &crate::report::marked(&line, at)[..]].concat()) }
                    self.dev.message(&t)?;
                }
                s => return Err(Box::new(s)),
            },
        }
        Ok(())
    }
    /// Shows the prompt and reads a line. None: the input has ended.
    fn next_command(&mut self) -> R<Option<Vec<u8>>> {
        let prompt = self.sv.prompt.clone();
        loop {
            match self.dev.direct_line(&prompt) {
                Ok(l) => return Ok(l),
                Err(e) => {
                    // Before the look at who wants what; see `interrupted`.
                    self.dev.interrupt.store(false, SeqCst);
                    self.must_end()?;
                    if self.dev.halted() { return Err(e.into()) }
                    self.dev.message(if e.code.num == codes::CTRLC.num { CTRLC.to_vec() } else { message(&e, b'%') }.as_slice())?;
                }
            }
        }
    }

    /// QUIT without a value in a line that was typed: False if the top frame has no prompt. The frame stays, with its
    /// outermost prompt only, and a trap that was at work here is over.
    pub fn quit_prompt(&mut self) -> bool {
        let Some(i) = self.outermost() else { return false };
        self.acts.truncate(i + 1);
        let at = self.frames.len() - 1;
        let f = self.top();
        if std::mem::take(&mut f.in_trap) {
            // What the trap's text still had to do; the action below it says how the frame goes on.
            let from = f.acts + 1;
            if i > from { self.acts.drain(from..i); }
            if self.trap_at == Some(at) { self.trap_at = None }
        }
        true
    }
    /// QUIT with a value leaves the prompt behind; whether the frame wants the value is another question.
    pub fn leave_prompt(&mut self) { if let Some(i) = self.outermost() { self.drop_prompt(i) } }
    /// ZCONTINUE: in a routine it does nothing, and at the only prompt of the lowest frame there is nothing to go on with.
    pub fn zcontinue(&mut self) -> R<()> {
        let Some(i) = self.innermost() else { return Ok(()) };
        let lowest = self.frames.len() == 1 && self.top().kind == Kind::Direct && self.top().rtn.is_none();
        if lowest && self.prompts(0) == 1 && !self.top().in_trap { return Ok(()) }
        self.drop_prompt(i);
        Err(Box::new(Stop::Cut))
    }
    /// The lowest frame has nothing left to do: a new prompt.
    pub fn ask_again(&mut self) {
        let from = self.top().acts;
        self.acts.truncate(from);
        self.top().in_trap = false;
        self.ask();
    }
    /// ZGOTO to this frame without a label: a prompt that BREAK brought is gone, the lowest frame's own prompt is there again.
    pub fn back_to_prompt(&mut self) {
        let Some(i) = self.outermost() else { return };
        if self.frames.len() == 1 && self.top().rtn.is_none() { self.acts.truncate(i + 1) } else { self.drop_prompt(i) }
    }

    /// An error in the typed line itself, or one that the frames above have let through: it is shown, and the prompt is back.
    /// No trap runs and no variable knows of it. False if the top frame has no prompt.
    pub fn typed_error(&mut self, f: &Fault) -> R<bool> {
        let Some(i) = self.innermost() else { return Ok(false) };
        self.acts.truncate(i + 1);
        let t = [&message(&f.e, b'%')[..], &f.more].concat();
        self.dev.message(&crate::report::chained(&t))?;
        Ok(true)
    }
    pub fn let_through(&mut self) -> R<bool> {
        let Some(i) = self.innermost() else { return Ok(false) };
        self.acts.truncate(i + 1);
        if !std::mem::replace(&mut self.sv.told, true) {
            let t = self.zstatus.splitn(3, |c| *c == b',').nth(2).unwrap_or(b"").to_vec();
            self.dev.message(&crate::report::chained(&t))?;
        }
        Ok(true)
    }

    fn show(&mut self, t: &[u8], place: &[u8]) -> R<()> { Ok(self.dev.message(&[t, b"\n\t\tAt M source location ", place].concat())?) }

    /// BREAK: its argument is run first, as XECUTE would; then there is a prompt until ZCONTINUE.
    pub fn do_break(&mut self, a: &[Ex]) -> R<()> {
        if let Some(e) = a.first() {
            let v = self.ex(e)?;
            let text = crate::eval::text_rc(&v);
            let code = self.compile(&text)?;
            self.acts.push(Act { code: Rc::new([K::Break(Box::new([]))]), pc: 0, lp: None });
            self.push(Kind::Xec, None, 0, 0)?;
            self.top().text = Some(text);
            self.acts.push(Act { code, pc: 0, lp: None });
            return Ok(());
        }
        if self.top().in_trap && !self.top().prompted && !self.zstatus.is_empty() {
            let mut it = self.zstatus.splitn(3, |c| *c == b',').skip(1);
            let (place, t) = (it.next().unwrap_or(b"").to_vec(), it.next().unwrap_or(b"").to_vec());
            self.sv.told = true;
            self.show(&t, &place)?;
        } else {
            let place = self.place(self.level());
            self.show(b"%YDB-I-BREAK, Break instruction encountered", &place)?;
        }
        self.ask();
        Ok(())
    }
    /// The interrupt flag was set: Ctrl-C. The caller sees to it that what was interrupted starts again after ZCONTINUE.
    pub fn interrupted(&mut self) -> R<()> {
        // In this order: whoever ends the job between the two sets the flag again, and it is seen at the next line.
        self.dev.interrupt.store(false, SeqCst);
        self.must_end()?;
        self.dev.message(CTRLC)?;
        self.ask();
        Ok(())
    }
}

pub fn prompt_act() -> Act { Act { code: Rc::new([K::Prompt]), pc: 0, lp: None } }

const CTRLC: &[u8] = b"%YDB-I-CTRLC, CTRL_C encountered";

/// Where a line that could not be compiled is wrong. Mistakes that only raise an error when they are reached come before the
/// one that ended the compilation.
fn wrong_at(line: &[u8]) -> Option<usize> {
    let found = m_parse::check_routine(b"X", &[b" ", line].concat()).1;
    found.iter().rfind(|p| !crate::report::is_call(p)).and_then(|p| p.at.checked_sub(1))
}
