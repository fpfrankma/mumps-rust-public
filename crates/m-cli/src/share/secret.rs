//! `m.server`: where the host listens, and two random keys. With one the caller shows that he may read the database's folder,
//! with the other the host shows that he is the one who wrote the file, before the caller tells him anything.

use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub type Key = [u8; 16];

pub struct Address { pub port: u16, pub caller: Key, pub host: Key }

pub fn path(dir: &Path) -> PathBuf { dir.join("m.server") }

impl Address {
    pub fn new(port: u16) -> io::Result<Address> { Ok(Address { port, caller: random()?, host: random()? }) }

    /// For the owner only, where the system knows such a thing; on Windows the folder's rights count.
    pub fn write(&self, dir: &Path) -> io::Result<()> {
        let mut o = OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        let line = format!("m {} {} {} .\n", self.port, hex(&self.caller), hex(&self.host));
        // On Windows an old file is not quite gone while somebody still reads it.
        for _ in 0..50 {
            if let Ok(mut f) = o.open(path(dir)) { return f.write_all(line.as_bytes()) }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        o.open(path(dir))?.write_all(line.as_bytes())
    }
    /// None: there is none, or it is not complete yet.
    pub fn read(dir: &Path) -> Option<Address> {
        let mut t = String::new();
        std::fs::File::open(path(dir)).ok()?.take(200).read_to_string(&mut t).ok()?;
        match t.split_whitespace().collect::<Vec<_>>()[..] {
            ["m", port, a, b, "."] => Some(Address { port: port.parse().ok()?, caller: unhex(a)?, host: unhex(b)? }),
            _ => None,
        }
    }
}

fn hex(k: &Key) -> String { k.iter().map(|b| format!("{b:02x}")).collect() }
fn unhex(s: &str) -> Option<Key> { (s.len() == 32).then(|| u128::from_str_radix(s, 16).ok()).flatten().map(u128::to_be_bytes) }

/// Takes the same time wherever the first difference is.
pub fn same(a: &Key, b: &Key) -> bool { a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) == 0 }

#[cfg(windows)]
fn random() -> io::Result<Key> {
    #[link(name = "bcrypt")]
    extern "system" { fn BCryptGenRandom(from: *mut core::ffi::c_void, to: *mut u8, len: u32, flags: u32) -> i32; }
    const USE_SYSTEM_PREFERRED: u32 = 2;
    let mut k = Key::default();
    // SAFETY: writes `len` bytes to a buffer of that length; without a provider of our own the first argument is null.
    match unsafe { BCryptGenRandom(std::ptr::null_mut(), k.as_mut_ptr(), k.len() as u32, USE_SYSTEM_PREFERRED) } {
        0 => Ok(k),
        n => Err(io::Error::other(format!("no random numbers from the system ({n:#x})"))),
    }
}
#[cfg(not(windows))]
fn random() -> io::Result<Key> {
    let mut k = Key::default();
    std::fs::File::open("/dev/urandom")?.read_exact(&mut k)?;
    Ok(k)
}
