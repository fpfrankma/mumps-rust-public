//! Write-ahead log: one record per commit, checked by length, CRC and a sequence number without gaps.
//!
//! Each record goes to the operating system in one write before the commit returns, so it survives the death of the
//! process. It survives a power cut only once the file has been synced.
use crate::engine::Log;
use crate::overlay::{Change, Overlay};
use crate::{SRes, StoreErr};
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::mpsc::Sender;

const MAGIC: &[u8; 8] = b"MSTLOG1\n";
/// Length and CRC, then the sequence number, which the CRC covers.
const HEAD: usize = 8;

pub struct LogFile {
    file: File,
    buf: Vec<u8>,
    /// Of the last record.
    pub seq: u64,
    pub len: u64,
    /// Sync each commit to the disk.
    sync: bool,
    /// Longer than this, the log's content should go to the database file: `call` is rung once.
    move_at: u64,
    call: Option<Sender<Call>>,
    /// Why the content could not be moved. Writers are told when the log has no more room.
    pub trouble: Option<StoreErr>,
    /// Set if a failed write could not be undone. Nothing more can be committed then.
    broken: Option<StoreErr>,
}

pub enum Call { Move, Stop }
/// Writers wait for the move at this multiple of `move_at`.
const ROOM: u64 = 4;

pub fn io_err(e: impl std::fmt::Display) -> StoreErr { StoreErr::Io(e.to_string()) }

impl LogFile {
    /// A new file for the records after `seq`.
    pub fn create(path: &Path, seq: u64, sync: bool, move_at: u64, call: Option<Sender<Call>>) -> io::Result<LogFile> {
        let mut file = File::options().write(true).create(true).truncate(true).open(path)?;
        file.write_all(MAGIC)?;
        if sync {
            file.sync_all()?;
            // Elsewhere than on Windows the folder must be synced too, or the new file may be missing after a power cut.
            #[cfg(unix)]
            if let Some(d) = path.parent() { File::open(d)?.sync_all()? }
        }
        Ok(LogFile { file, buf: vec![], seq, len: MAGIC.len() as u64, sync, move_at, call, trouble: None, broken: None })
    }
    pub fn is_empty(&self) -> bool { self.len == MAGIC.len() as u64 }
    /// For tests: a file that cannot be written to.
    #[doc(hidden)]
    pub fn replace_file(&mut self, f: File) { self.file = f }
    pub fn handle(&self) -> io::Result<File> { self.file.try_clone() }

    fn no_room(&self) -> bool { self.len / ROOM > self.move_at }
    fn write_record(&mut self) -> io::Result<()> {
        self.file.write_all(&self.buf)?;
        if self.sync { self.file.sync_data()? }
        Ok(())
    }
}

impl Log for LogFile {
    fn append(&mut self, c: &Change) -> SRes<()> {
        if let Some(e) = &self.broken { return Err(e.clone()) }
        if let (true, Some(e)) = (self.no_room(), &self.trouble) { return Err(e.clone()) }
        encode(c, self.seq + 1, &mut self.buf)?;
        if let Err(e) = self.write_record() {
            // Take the half-written record away, or everything after it would be lost at the next start.
            if let Err(worse) = self.file.set_len(self.len).and_then(|_| self.file.seek(SeekFrom::Start(self.len))) {
                self.broken = Some(io_err(format!("log unusable: {e}; {worse}")));
            }
            return Err(io_err(e));
        }
        self.len += self.buf.len() as u64;
        self.seq += 1;
        if self.buf.capacity() > 1 << 20 { self.buf = vec![] }
        if self.len > self.move_at {
            if let Some(c) = self.call.take() { let _ = c.send(Call::Move); }
        }
        Ok(())
    }
    fn full(&self) -> bool { self.no_room() && self.trouble.is_none() }
}

fn encode(c: &Change, seq: u64, b: &mut Vec<u8>) -> SRes<()> {
    fn put(b: &mut Vec<u8>, s: &[u8]) {
        b.extend_from_slice(&(s.len() as u32).to_le_bytes());
        b.extend_from_slice(s);
    }
    fn counts(b: &mut Vec<u8>, dead: usize, live: usize) {
        b.extend_from_slice(&(dead as u32).to_le_bytes());
        b.extend_from_slice(&(live as u32).to_le_bytes());
    }
    b.clear();
    b.extend_from_slice(&[0; HEAD]);
    b.extend_from_slice(&seq.to_le_bytes());
    match c {
        Change::Set(k, v) => {
            counts(b, 0, 1);
            put(b, k);
            put(b, v);
        }
        Change::Kill(lo, hi) => {
            counts(b, 1, 0);
            put(b, lo);
            put(b, hi);
        }
        Change::Many(o) => {
            counts(b, o.dead.len(), o.live.len());
            for (x, y) in o.dead.iter().chain(o.live.iter()) {
                put(b, x);
                put(b, y);
            }
        }
    }
    let n = u32::try_from(b.len() - HEAD).map_err(|_| io_err("transaction larger than 4 GB"))?;
    b[..4].copy_from_slice(&n.to_le_bytes());
    let crc = crc32(crc32(0, &n.to_le_bytes()), &b[HEAD..]);
    b[4..HEAD].copy_from_slice(&crc.to_le_bytes());
    Ok(())
}

fn decode(b: &[u8]) -> Option<(u64, Overlay)> {
    fn num(b: &mut &[u8]) -> Option<usize> {
        let (n, rest) = b.split_first_chunk::<4>()?;
        *b = rest;
        Some(u32::from_le_bytes(*n) as usize)
    }
    fn bytes(b: &mut &[u8]) -> Option<Vec<u8>> {
        let n = num(b)?;
        let (s, rest) = b.split_at_checked(n)?;
        *b = rest;
        Some(s.to_vec())
    }
    let (seq, mut b) = b.split_first_chunk::<8>()?;
    let (dead, live) = (num(&mut b)?, num(&mut b)?);
    let mut o = Overlay::default();
    for _ in 0..dead {
        let (lo, hi) = (bytes(&mut b)?, bytes(&mut b)?);
        o.dead.add(&lo, &hi);
    }
    for _ in 0..live {
        let (k, v) = (bytes(&mut b)?, bytes(&mut b)?);
        o.live.insert(k, v);
    }
    Some((u64::from_le_bytes(*seq), o))
}

/// Gives the records after `seq` to `f`, in order, and returns the last number seen. Stops without an error at the first
/// record that is damaged or cut short, or that does not follow the one before: nothing after it can be trusted.
pub fn replay(path: &Path, mut seq: u64, mut f: impl FnMut(Overlay) -> SRes<()>) -> SRes<u64> {
    records(path, |at, o| {
        if at <= seq { return Ok(true) }
        if at != seq + 1 { return Ok(false) }
        f(o)?;
        seq = at;
        Ok(true)
    })?;
    Ok(seq)
}

/// The number of the first record, if there is a whole one.
pub fn first(path: &Path) -> SRes<Option<u64>> {
    let mut n = None;
    records(path, |at, _| { n = Some(at); Ok(false) })?;
    Ok(n)
}

/// Gives each record to `f` until one is damaged or cut short, or `f` says false.
fn records(path: &Path, mut f: impl FnMut(u64, Overlay) -> SRes<bool>) -> SRes<()> {
    let file = File::open(path).map_err(io_err)?;
    let mut left = file.metadata().map_err(io_err)?.len();
    let mut r = BufReader::with_capacity(1 << 20, file);
    let mut head = [0; HEAD];
    if left < HEAD as u64 { return Ok(()) }
    r.read_exact(&mut head).map_err(io_err)?;
    if head != *MAGIC { return Ok(()) }
    left -= HEAD as u64;
    let mut body = vec![];
    while left >= HEAD as u64 {
        r.read_exact(&mut head).map_err(io_err)?;
        left -= HEAD as u64;
        let (n, crc) = head.split_at(4);
        let len = u32::from_le_bytes([n[0], n[1], n[2], n[3]]) as u64;
        if len > left { break }
        body.resize(len as usize, 0);
        r.read_exact(&mut body).map_err(io_err)?;
        left -= len;
        if crc32(crc32(0, n), &body).to_le_bytes() != *crc { break }
        let Some((at, o)) = decode(&body) else { break };
        if !f(at, o)? { break }
    }
    Ok(())
}

/// The usual CRC-32 (zlib's), eight bytes at a time.
fn crc32(start: u32, b: &[u8]) -> u32 {
    static T: [[u32; 256]; 8] = tables();
    let mut c = !start;
    let mut eights = b.chunks_exact(8);
    for x in &mut eights {
        c ^= u32::from_le_bytes([x[0], x[1], x[2], x[3]]);
        c = T[7][(c & 255) as usize] ^ T[6][(c >> 8 & 255) as usize] ^ T[5][(c >> 16 & 255) as usize] ^ T[4][(c >> 24) as usize]
            ^ T[3][x[4] as usize] ^ T[2][x[5] as usize] ^ T[1][x[6] as usize] ^ T[0][x[7] as usize];
    }
    for x in eights.remainder() { c = T[0][((c ^ *x as u32) & 255) as usize] ^ c >> 8 }
    !c
}
const fn tables() -> [[u32; 256]; 8] {
    let mut t = [[0; 256]; 8];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 == 1 { 0xEDB8_8320 ^ c >> 1 } else { c >> 1 };
            k += 1;
        }
        t[0][i] = c;
        i += 1;
    }
    let mut n = 1;
    while n < 8 {
        let mut i = 0;
        while i < 256 {
            t[n][i] = t[n - 1][i] >> 8 ^ t[0][(t[n - 1][i] & 255) as usize];
            i += 1;
        }
        n += 1;
    }
    t
}

#[cfg(test)]
mod tests {
    #[test]
    fn crc_is_the_usual_one() {
        assert_eq!(super::crc32(0, b"123456789"), 0xCBF4_3926);
        assert_eq!(super::crc32(super::crc32(0, b"1234567890abcd"), b"efghijklmnop"), super::crc32(0, b"1234567890abcdefghijklmnop"));
    }
}
