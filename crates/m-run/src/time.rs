//! Clocks and dates.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Days of $HOROLOG (from 31 December 1840) at 1 January 1970.
const EPOCH: i64 = 47117;

fn since_epoch() -> Duration { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default() }

#[cfg(windows)]
mod zone {
    #[repr(C)]
    #[derive(Default)]
    struct FileTime { low: u32, high: u32 }
    #[link(name = "kernel32")]
    extern "system" { fn FileTimeToLocalFileTime(utc: *const FileTime, local: *mut FileTime) -> i32; }

    /// Seconds to add to UTC to get local time.
    pub fn offset(utc: i64) -> i64 {
        let ticks = (utc + 11_644_473_600) * 10_000_000;
        let (u, mut l) = (FileTime { low: ticks as u32, high: (ticks >> 32) as u32 }, FileTime::default());
        // SAFETY: both structures have the layout Windows expects and live through the call.
        if unsafe { FileTimeToLocalFileTime(&u, &mut l) } == 0 { return 0 }
        ((((l.high as i64) << 32) | l.low as i64) - ticks) / 10_000_000
    }
}
#[cfg(unix)]
mod zone {
    /// `struct tm` of Linux and macOS, with room to spare.
    #[repr(C)]
    struct Tm { fields: [i32; 9], pad: i32, gmtoff: i64, more: [i64; 4] }
    extern "C" { fn localtime_r(t: *const i64, tm: *mut Tm) -> *mut Tm; }

    pub fn offset(utc: i64) -> i64 {
        let mut tm = Tm { fields: [0; 9], pad: 0, gmtoff: 0, more: [0; 4] };
        // SAFETY: the buffer is at least as large as `struct tm`.
        if unsafe { localtime_r(&utc, &mut tm) }.is_null() { 0 } else { tm.gmtoff }
    }
}

fn split(secs: i64) -> (i64, i64) { (secs.div_euclid(86400) + EPOCH, secs.rem_euclid(86400)) }

pub fn horolog() -> String {
    let t = since_epoch().as_secs() as i64;
    let (d, s) = split(t + zone::offset(t));
    format!("{d},{s}")
}
/// $ZHOROLOG: days, seconds, microseconds, seconds west of UTC.
pub fn zhorolog() -> String {
    let now = since_epoch();
    let t = now.as_secs() as i64;
    let off = zone::offset(t);
    let (d, s) = split(t + off);
    format!("{d},{s},{},{}", now.subsec_micros(), -off)
}
/// Microseconds since 1970, $ZUT.
pub fn zut() -> i64 { since_epoch().as_micros() as i64 }

pub fn seed(job: u32) -> u64 { (since_epoch().as_nanos() as u64) ^ ((job as u64) << 40) }

/// Year, month and day of a $HOROLOG day.
pub fn civil(day: i64) -> (i64, i64, i64) {
    // Howard Hinnant's days-to-civil, counted from 1 March of year 0.
    let z = day - EPOCH + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}

const MONTHS: [&str; 12] = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];
const DAYS: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

/// $ZDATE. `months` and `days` are the caller's own comma lists. None: a wrong format.
pub fn zdate(day: i64, sec: i64, fmt: &[u8], months: Option<&[u8]>, days: Option<&[u8]>) -> Option<Vec<u8>> {
    let (y, m, d) = civil(day);
    let name = |list: Option<&[u8]>, i: usize, own: &[&str]| -> Vec<u8> {
        match list {
            Some(l) if !l.is_empty() => l.split(|c| *c == b',').nth(i).unwrap_or(b"").to_vec(),
            _ => own[i].as_bytes().to_vec(),
        }
    };
    let (h, mi, s) = (sec / 3600, sec / 60 % 60, sec % 60);
    let mut o = vec![];
    let mut f = fmt;
    while let Some(c) = f.first() {
        let is = |w: &str| f.starts_with(w.as_bytes());
        let (n, t): (usize, Vec<u8>) = if is("YEAR") { (4, format!("{y:04}").into_bytes()) }
        else if is("YY") {
            // As many digits of the year as there are letters.
            let n = f.iter().take_while(|c| **c == b'Y').count();
            let y = if n < 4 { y % 10i64.pow(n as u32) } else { y };
            (n, format!("{y:0n$}").into_bytes())
        }
        else if is("MON") { (3, name(months, m as usize - 1, &MONTHS)) }
        else if is("MM") { (2, format!("{m:02}").into_bytes()) }
        else if is("DAY") { (3, name(days, (day + 4).rem_euclid(7) as usize, &DAYS)) }
        else if is("DD") { (2, format!("{d:02}").into_bytes()) }
        else if is("24") { (2, format!("{h:02}").into_bytes()) }
        else if is("12") { (2, format!("{:02}", (h + 11) % 12 + 1).into_bytes()) }
        else if is("60") { (2, format!("{mi:02}").into_bytes()) }
        else if is("SS") { (2, format!("{s:02}").into_bytes()) }
        else if is("AM") { (2, if h < 12 { b"AM".to_vec() } else { b"PM".to_vec() }) }
        else if b" *+,-./:;|".contains(c) { (1, vec![*c]) }
        else { return None };
        o.extend(t);
        f = &f[n..];
    }
    Some(o)
}
