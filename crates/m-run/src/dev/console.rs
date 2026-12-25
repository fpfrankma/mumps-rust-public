//! The few system calls a real terminal needs. The terminal is kept in raw mode all the time, on Linux and on Windows, and
//! `line.rs` does what the system's line editor would do between READs. So all systems and the pipe mode behave alike.

/// Rows and columns, if standard output is a terminal.
pub fn size() -> Option<(i64, i64)> { sys::size() }
/// Raw mode on, or back to what it was.
pub fn raw(on: bool) { sys::raw(on) }
/// Waits a little for input. True: a read will not block.
pub fn ready(ms: i32) -> bool { sys::ready(ms) }

/// Reads what was typed. A console gives UTF-8 as every other terminal does today, whatever code page it was set to.
#[cfg(windows)]
pub fn read(_from: &mut impl std::io::Read, b: &mut [u8]) -> std::io::Result<usize> { sys::read(b) }
#[cfg(not(windows))]
pub fn read(from: &mut impl std::io::Read, b: &mut [u8]) -> std::io::Result<usize> { from.read(b) }

/// Is standard input (0) or output (1) a file on disk?
pub fn on_disk(n: u8) -> bool { sys::on_disk(n) }

/// The terminal's name, for $PRINCIPAL. Windows has none.
pub fn name() -> Option<Vec<u8>> {
    let link = std::fs::read_link("/proc/self/fd/0").ok().and_then(|p| p.to_str().map(|s| s.as_bytes().to_vec()));
    link.filter(|n| n.starts_with(b"/dev/"))
}

#[cfg(not(windows))]
fn regular(n: u8) -> bool { std::fs::metadata(format!("/dev/fd/{n}")).is_ok_and(|m| m.is_file()) }

#[cfg(windows)]
mod sys {
    use std::sync::Mutex;
    type Handle = *mut core::ffi::c_void;
    #[repr(C)]
    #[derive(Default)]
    struct Info { size: [i16; 2], cursor: [i16; 2], attr: u16, window: [i16; 4], max: [i16; 2] }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n: u32) -> Handle;
        fn GetConsoleMode(h: Handle, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: Handle, mode: u32) -> i32;
        fn GetConsoleScreenBufferInfo(h: Handle, i: *mut Info) -> i32;
        fn GetFileType(h: Handle) -> u32;
        fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
        fn GetConsoleOutputCP() -> u32;
        fn SetConsoleOutputCP(cp: u32) -> i32;
        fn ReadConsoleW(h: Handle, b: *mut u16, len: u32, got: *mut u32, control: *const core::ffi::c_void) -> i32;
    }
    const UTF8: u32 = 65001;
    const IN: u32 = -10i32 as u32;
    const OUT: u32 = -11i32 as u32;
    /// Input mode, output mode and output code page as we found them.
    static OLD: Mutex<Option<(u32, u32, u32)>> = Mutex::new(None);

    // SAFETY, for all below: plain calls on the process's own standard handles with pointers to local variables.
    fn mode(n: u32) -> Option<u32> {
        let mut m = 0;
        unsafe { (GetConsoleMode(GetStdHandle(n), &mut m) != 0).then_some(m) }
    }
    fn set(n: u32, m: u32) { unsafe { SetConsoleMode(GetStdHandle(n), m); } }

    pub fn raw(on: bool) {
        let mut old = OLD.lock().unwrap_or_else(|e| e.into_inner());
        if on {
            let (Some(i), Some(o)) = (mode(IN), mode(OUT)) else { return };
            old.get_or_insert((i, o, unsafe { GetConsoleOutputCP() }));
            unsafe { SetConsoleOutputCP(UTF8); }
            set(IN, 0x200); // virtual terminal input only: no line editing, echo or Ctrl-C handling
            set(OUT, 0x1 | 0x4 | 0x8); // process control characters and escape sequences; LF does not return the carriage
        } else if let Some((i, o, cp)) = old.take() {
            unsafe { SetConsoleOutputCP(cp); }
            set(IN, i);
            set(OUT, o);
        }
    }
    /// ReadFile gives zeros for everything outside ASCII when the input code page is UTF-8, so this asks for UTF-16.
    pub fn read(b: &mut [u8]) -> std::io::Result<usize> {
        static HALF: Mutex<Option<u16>> = Mutex::new(None);
        // One unit of UTF-16 becomes at most three bytes; one place is for a half pair left from the last time.
        let mut w = [0u16; 1024];
        let most = (b.len() / 3).min(w.len());
        let mut half = HALF.lock().unwrap_or_else(|e| e.into_inner());
        let at = half.take().map_or(0, |h| { w[0] = h; 1 });
        let mut got = 0u32;
        if unsafe { ReadConsoleW(GetStdHandle(IN), w[at..].as_mut_ptr(), (most - at) as u32, &mut got, std::ptr::null()) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut all = &w[..at + got as usize];
        if let Some((l @ 0xD800..=0xDBFF, rest)) = all.split_last() { (*half, all) = (Some(*l), rest) }
        if all.is_empty() { return Err(std::io::ErrorKind::Interrupted.into()) }
        let text = String::from_utf16_lossy(all);
        b[..text.len()].copy_from_slice(text.as_bytes());
        Ok(text.len())
    }
    pub fn on_disk(n: u8) -> bool { unsafe { GetFileType(GetStdHandle(if n == 0 { IN } else { OUT })) == 1 } }
    pub fn size() -> Option<(i64, i64)> {
        let mut i = Info::default();
        if unsafe { GetConsoleScreenBufferInfo(GetStdHandle(OUT), &mut i) } == 0 { return None }
        Some(((i.window[3] - i.window[1] + 1) as i64, (i.window[2] - i.window[0] + 1) as i64))
    }
    pub fn ready(ms: i32) -> bool { unsafe { WaitForSingleObject(GetStdHandle(IN), ms as u32) == 0 } }
}

#[cfg(target_os = "linux")]
mod sys {
    use std::sync::Mutex;
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Termios { i: u32, o: u32, c: u32, l: u32, line: u8, cc: [u8; 32], ispeed: u32, ospeed: u32 }
    #[repr(C)]
    struct Poll { fd: i32, events: i16, revents: i16 }
    extern "C" {
        fn tcgetattr(fd: i32, t: *mut Termios) -> i32;
        fn tcsetattr(fd: i32, how: i32, t: *const Termios) -> i32;
        fn poll(p: *mut Poll, n: u64, ms: i32) -> i32;
        fn ioctl(fd: i32, what: u64, arg: *mut [u16; 4]) -> i32;
    }
    static OLD: Mutex<Option<Termios>> = Mutex::new(None);

    // SAFETY, for all below: plain calls on descriptors 0 and 1 with pointers to local variables of the layout glibc and
    // musl use on 64-bit Linux.
    pub fn raw(on: bool) {
        let mut old = OLD.lock().unwrap_or_else(|e| e.into_inner());
        if on {
            let mut t = Termios::default();
            if unsafe { tcgetattr(0, &mut t) } != 0 { return }
            old.get_or_insert(t);
            t.i &= !(0o1 | 0o2 | 0o10 | 0o40 | 0o100 | 0o200 | 0o400 | 0o2000); // no break, parity, CR/LF or Ctrl-S/Q handling
            t.o &= !0o1; // no output processing
            t.l &= !(0o1 | 0o2 | 0o10 | 0o100000); // no signals, line editing, echo or extended keys
            (t.cc[5], t.cc[6]) = (0, 1); // VTIME, VMIN: a read returns with the first byte
            unsafe { tcsetattr(0, 1, &t); }
        } else if let Some(t) = old.take() {
            unsafe { tcsetattr(0, 1, &t); }
        }
    }
    pub fn on_disk(n: u8) -> bool { super::regular(n) }
    pub fn size() -> Option<(i64, i64)> {
        let mut w = [0u16; 4];
        (unsafe { ioctl(1, 0x5413, &mut w) } == 0 && w[0] > 0 && w[1] > 0).then_some((w[0] as i64, w[1] as i64))
    }
    pub fn ready(ms: i32) -> bool {
        let mut p = Poll { fd: 0, events: 1, revents: 0 };
        unsafe { poll(&mut p, 1, ms) > 0 }
    }
}

/// Other systems: works like a dumb line terminal until somebody needs more.
#[cfg(not(any(windows, target_os = "linux")))]
mod sys {
    pub fn raw(_on: bool) {}
    pub fn on_disk(n: u8) -> bool { super::regular(n) }
    pub fn size() -> Option<(i64, i64)> { None }
    pub fn ready(_ms: i32) -> bool { true }
}
