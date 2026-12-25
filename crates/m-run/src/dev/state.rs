//! What every device has: the cursor, the page size, and the values behind $KEY, $ZB, $ZA, $ZEOF and $DEVICE.

use super::codes;
use super::params::Par;
use super::queue::Limit;
use m_value::{MErr, Res, Val};

#[derive(Clone, Debug)]
pub struct State {
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub length: i64,
    pub wrap: bool,
    pub key: Vec<u8>,
    pub zb: Vec<u8>,
    pub za: i64,
    pub zeof: bool,
    pub device: Vec<u8>,
    pub exception: Vec<u8>,
}

impl State {
    pub fn new(width: i64, length: i64) -> State {
        State { x: 0, y: 0, width, length, wrap: true, key: vec![], zb: vec![], za: 0, zeof: false, device: vec![], exception: vec![] }
    }

    pub fn down(&mut self, n: i64) {
        self.y = self.y.saturating_add(n);
        if self.length > 0 { self.y %= self.length }
    }

    pub fn wraps(&self) -> bool { self.wrap && self.width > 0 }

    /// WIDTH=0 means no limit; any other width also turns wrapping on.
    pub fn set_width(&mut self, w: i64) {
        self.width = w;
        self.wrap = w > 0;
    }

    pub fn set_length(&mut self, p: &Par) -> Res<()> {
        self.length = positive(p)?;
        Ok(())
    }

    /// A READ ended by these characters ("" when it ended by count or time).
    pub fn ended(&mut self, by: &[u8]) {
        self.key = by.to_vec();
        self.zb = by.to_vec();
    }

    /// Where `?n` leaves the cursor once its spaces are out. YottaDB counts the wrapped lines here a second time.
    pub fn tabbed(&mut self, n: i64) {
        if self.wraps() && n >= self.width {
            self.down(n / self.width);
            self.x = n % self.width;
        } else {
            self.x = n;
        }
    }

    pub fn at_eof(&mut self) {
        self.zeof = true;
        self.za = 9;
        self.device = b"1,Device detected EOF".to_vec();
        self.x = 0;
        self.down(1);
        self.ended(b"");
    }

    /// A command on the device went well.
    pub fn fine(&mut self) {
        self.za = 0;
        if self.device != b"0" { self.device = b"0".to_vec() }
    }

    /// A command on the device failed; the reason goes to $DEVICE.
    pub fn failed(&mut self, e: MErr) -> MErr {
        self.za = 9;
        self.device = [b"1,", e.code.text.as_bytes()].concat();
        e
    }
}

/// WIDTH, LENGTH: negative numbers are refused.
pub fn positive(p: &Par) -> Res<i64> {
    let n = p.int()?;
    if n < 0 { return Err(MErr::new(codes::DEVPARMNEG)) }
    Ok(n)
}

/// How a CLOSE ended.
pub enum Closed {
    Gone,
    /// CLOSE dev:NODESTROY and closed terminals: the next OPEN finds the device's state again.
    Kept,
    /// CLOSE of one socket out of several.
    Open,
}

/// Something with a name that OPEN made. The current device answers all of these.
pub trait Dev {
    fn st(&self) -> &State;
    fn st_mut(&mut self) -> &mut State;
    /// ZWRITE and ZSHOW cut their lines after so many characters, wherever $X is and even with NOWRAP. 0: not at all.
    fn cut(&self) -> i64 { self.st().width }
    /// State behind $KEY, $ZB, $ZA, $ZEOF and $DEVICE, where input is a stream of its own.
    fn st_in(&self) -> &State { self.st() }
    /// OPEN of a device that is already open, or was closed but kept.
    fn reopen(&mut self, _ps: &[Par], _lim: &Limit) -> Res<bool> { Ok(true) }
    fn use_dev(&mut self, ps: &[Par]) -> Res<()>;
    fn write(&mut self, b: &[u8]) -> Res<()>;
    fn newline(&mut self) -> Res<()>;
    fn page(&mut self) -> Res<()>;
    /// `?n`, only called for n beyond $X.
    fn tab(&mut self, n: i64) -> Res<()> {
        const SPACES: [u8; 256] = [b' '; 256];
        let mut left = n - self.st().x;
        while left > 0 {
            let k = left.min(256);
            self.write(&SPACES[..k as usize])?;
            left -= k;
        }
        self.st_mut().tabbed(n);
        Ok(())
    }
    /// `/name(args)`. The bool is for $TEST where the word can time out.
    fn control(&mut self, _name: &[u8], _args: &[Val], _lim: &Limit) -> Res<Option<bool>> { Ok(None) }
    fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)>;
    fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)>;
    fn flush(&mut self) -> Res<()>;
    fn close(&mut self, ps: &[Par]) -> Res<Closed>;
    /// What ZSHOW "D" says after the name.
    fn show(&self) -> Vec<Vec<u8>>;
    /// The exit status of a PIPE's process, for $ZCLOSE.
    fn status(&self) -> Option<i64> { None }
    /// Direct mode needs the terminal itself; the end of input on device 0 ends the job.
    fn as_term(&mut self) -> Option<&mut super::term::Term> { None }
    fn as_std(&mut self) -> Option<&mut super::file::Std> { None }
    fn as_socket(&mut self) -> Option<&mut super::socket::SocketDev> { None }
    /// $ZSOCKET: a property of the socket with this index, `sub` choosing one delimiter.
    fn socket(&self, _what: &[u8], _index: Option<i64>, _sub: Option<i64>) -> Res<Vec<u8>> { Err(MErr::new(codes::ZSOCKETNOTSOCK)) }
}
