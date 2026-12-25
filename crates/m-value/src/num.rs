//! Exact decimal numbers as YottaDB has them: 18 significant digits, magnitude 1E-43 up to but not including 1E47.
//! Results are cut to 18 digits toward zero, never rounded; too large is NUMOFLOW and too small becomes 0. Only `**` with
//! a fractional (or huge) exponent goes through floating point, because YottaDB's does and its last digits show it.
use crate::err::{codes, MErr};
use crate::Res;
use std::cmp::Ordering;

/// Value = m * 10^e, |m| < 10^18. One form per value: integers below 10^18 have e = 0, everything else has no trailing
/// zero digit in `m` (so e < 0 for fractions, e > 0 for large integers). Integer arithmetic then needs no scaling.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Num {
    m: i64,
    e: i16,
}

/// The first integer `Num` cannot always hold exactly, and the first that `Val::Int` must not hold.
pub const LIMIT: i64 = 1_000_000_000_000_000_000;
const ULIMIT: u64 = LIMIT as u64;
/// Decimal exponents of the largest and smallest magnitudes, for a value written 0.ddd * 10^n.
const MAX_MAG: i32 = 47;
const MIN_MAG: i32 = -42;

const POW10: [u64; 20] = {
    let mut t = [1u64; 20];
    let mut i = 1;
    while i < 20 {
        t[i] = t[i - 1] * 10;
        i += 1;
    }
    t
};

fn digits(m: u64) -> i32 { m.checked_ilog10().map_or(0, |d| d as i32 + 1) }

impl Num {
    pub const ZERO: Num = Num { m: 0, e: 0 };
    pub const ONE: Num = Num { m: 1, e: 0 };

    /// Integers of 19 digits lose their last one, as every number in YottaDB does.
    pub fn from_i64(i: i64) -> Num {
        if -LIMIT < i && i < LIMIT {
            return Num { m: i, e: 0 };
        }
        // 19 digits: always in range
        Num::build(i < 0, i.unsigned_abs() / 10, 1).unwrap_or(Num::ZERO)
    }

    /// The one form of ±m * 10^e, with the range check. `m` < 10^18.
    fn build(neg: bool, mut m: u64, mut e: i32) -> Res<Num> {
        if m == 0 {
            return Ok(Num::ZERO);
        }
        let mag = digits(m) + e;
        if mag > MAX_MAG {
            return Err(MErr::new(codes::NUMOFLOW));
        }
        if mag < MIN_MAG {
            return Ok(Num::ZERO);
        }
        if e > 0 && mag <= 18 {
            m *= POW10[e as usize];
            e = 0;
        }
        if e != 0 {
            while e < -8 && m % 100_000_000 == 0 {
                m /= 100_000_000;
                e += 8;
            }
            while e != 0 && m % 10 == 0 {
                m /= 10;
                e += 1;
            }
        }
        Ok(Num { m: if neg { -(m as i64) } else { m as i64 }, e: e as i16 })
    }

    /// As `build`, for a longer mantissa: digits after the 18th are dropped.
    fn build_wide(neg: bool, m: u128, e: i32) -> Res<Num> {
        if m < ULIMIT as u128 {
            return Num::build(neg, m as u64, e);
        }
        let mut drop = m.ilog10() as i32 - 17;
        let mut m = m;
        let e = e + drop;
        while drop > 19 {
            m /= POW10[19] as u128;
            drop -= 19;
        }
        Num::build(neg, (m / POW10[drop as usize] as u128) as u64, e)
    }

    /// Longest numeric prefix: signs, digits, one point, exponent.
    pub fn parse_prefix(b: &[u8]) -> Res<Num> {
        let mut i = 0;
        let mut neg = false;
        while let Some(c @ (b'+' | b'-')) = b.get(i) {
            neg ^= *c == b'-';
            i += 1;
        }
        let (mut m, mut n, mut e) = (0u64, 0, 0i64); // n: significant digits kept
        let mut point = false;
        while let Some(&c) = b.get(i) {
            match c {
                b'0'..=b'9' => {
                    if n < 18 {
                        m = m * 10 + (c - b'0') as u64;
                        n += (m != 0) as i32;
                        e -= point as i64;
                    } else {
                        e += !point as i64;
                    }
                }
                b'.' if !point => point = true,
                _ => break,
            }
            i += 1;
        }
        if m == 0 {
            return Ok(Num::ZERO);
        }
        if b.get(i) == Some(&b'E') {
            i += 1;
            let minus = b.get(i) == Some(&b'-');
            if minus || b.get(i) == Some(&b'+') {
                i += 1;
            }
            let mut x = 0i64;
            while let Some(c @ b'0'..=b'9') = b.get(i) {
                x = (x * 10 + (c - b'0') as i64).min(1 << 40);
                i += 1;
            }
            e += if minus { -x } else { x };
        }
        Num::build(neg, m, e.clamp(-1 << 30, 1 << 30) as i32)
    }

    /// The number if `b` is exactly a canonical number, as collation needs it: no needless sign, zero or point, at most
    /// 18 significant digits, and in range.
    pub fn parse_canonical(b: &[u8]) -> Option<Num> {
        let neg = b.first() == Some(&b'-');
        let d = &b[neg as usize..];
        match d {
            [b'0'] => return if neg { None } else { Some(Num::ZERO) },
            [b'1'..=b'9' | b'.', ..] => {}
            _ => return None,
        }
        let (mut m, mut point, mut zeros) = (0u64, None, 0usize);
        for (i, &c) in d.iter().enumerate() {
            match c {
                b'0' if point.is_none() || m != 0 => zeros += 1,
                b'0' => {}
                b'1'..=b'9' => {
                    // zeros count as digits only once another digit follows them
                    if zeros >= 18 || (m != 0 && digits(m) as usize + zeros + 1 > 18) {
                        return None;
                    }
                    m = m * POW10[zeros + 1] + (c - b'0') as u64;
                    zeros = 0;
                }
                b'.' if point.is_none() => {
                    if i + 1 == d.len() {
                        return None;
                    }
                    point = Some(i);
                    if zeros > 0 {
                        if digits(m) as usize + zeros > 18 {
                            return None; // the fraction ends in a nonzero digit, so these zeros are significant
                        }
                        m *= POW10[zeros];
                        zeros = 0;
                    }
                }
                _ => return None,
            }
        }
        let e = match point {
            Some(_) if zeros > 0 || m == 0 || d.last() == Some(&b'0') => return None,
            Some(p) => -((d.len() - p - 1) as i64),
            None => zeros as i64,
        };
        if !(-100..=100).contains(&e) {
            return None;
        }
        Num::build(neg, m, e as i32).ok().filter(|n| !n.is_zero())
    }

    pub fn to_bytes(self) -> Vec<u8> {
        let mut v = Vec::with_capacity(20);
        self.push_to(&mut v);
        v
    }

    /// Appends the canonical text.
    pub fn push_to(self, out: &mut Vec<u8>) {
        if self.e == 0 {
            return push_int(self.m, out);
        }
        if self.m < 0 {
            out.push(b'-');
        }
        self.push_abs(out);
    }

    /// Appends the canonical text without the sign.
    pub(crate) fn push_abs(self, out: &mut Vec<u8>) {
        let mut buf = [0u8; 20];
        let d = int_text(self.m.unsigned_abs(), &mut buf);
        let e = self.e as i32;
        if e >= 0 {
            out.extend_from_slice(d);
            out.resize(out.len() + e as usize, b'0');
        } else if d.len() as i32 > -e {
            let (i, f) = d.split_at((d.len() as i32 + e) as usize);
            out.extend_from_slice(i);
            out.push(b'.');
            out.extend_from_slice(f);
        } else {
            out.push(b'.');
            out.resize(out.len() + (-e) as usize - d.len(), b'0');
            out.extend_from_slice(d);
        }
    }

    /// The integer if `Val::Int` may hold it: a whole number below 10^18 in magnitude.
    pub fn as_i64(self) -> Option<i64> { if self.e == 0 { Some(self.m) } else { None } }

    /// Truncated toward zero, clamped to i64.
    pub fn trunc_i64(self) -> i64 {
        match self.e {
            0 => self.m,
            e if e < -18 => 0,
            e if e < 0 => self.m / POW10[-e as usize] as i64,
            e => {
                let p = POW10.get(e as usize).and_then(|p| i64::try_from(*p).ok());
                p.and_then(|p| self.m.checked_mul(p)).unwrap_or(if self.m < 0 { i64::MIN } else { i64::MAX })
            }
        }
    }

    pub fn is_zero(self) -> bool { self.m == 0 }
    pub fn is_neg(self) -> bool { self.m < 0 }
    pub fn neg(self) -> Num { Num { m: -self.m, e: self.e } }
    fn abs(self) -> u64 { self.m.unsigned_abs() }
    fn mag(self) -> i32 { digits(self.abs()) + self.e as i32 }

    /// The parts of the magnitude: up to 18 digits without trailing zeros past the point, and their exponent.
    pub(crate) fn parts(self) -> (u64, i32) { (self.abs(), self.e as i32) }
    pub(crate) fn from_parts(neg: bool, m: u64, e: i32) -> Res<Num> { Num::build(neg, m, e) }

    /// The smaller operand loses the digits below the larger one's 18th before they are added, so 1E18-1 is 1E18.
    pub fn add(self, o: Num) -> Res<Num> {
        let (sum, e) = if self.e == o.e {
            let s = self.m + o.m;
            if self.e == 0 && -LIMIT < s && s < LIMIT {
                return Ok(Num { m: s, e: 0 });
            }
            (s, self.e as i32)
        } else {
            if self.m == 0 {
                return Ok(o);
            }
            if o.m == 0 {
                return Ok(self);
            }
            let e = (self.mag().max(o.mag()) - 18).max(self.e.min(o.e) as i32);
            (self.scaled(e) + o.scaled(e), e)
        };
        let (neg, s) = (sum < 0, sum.unsigned_abs());
        if s >= ULIMIT { Num::build(neg, s / 10, e + 1) } else { Num::build(neg, s, e) }
    }
    /// The signed value in units of 10^e, cut toward zero. The caller makes sure it fits 18 digits.
    fn scaled(self, e: i32) -> i64 {
        let d = self.e as i32 - e;
        if d >= 0 { self.m * POW10[d as usize] as i64 } else if d < -18 { 0 } else { self.m / POW10[-d as usize] as i64 }
    }
    pub fn sub(self, o: Num) -> Res<Num> { self.add(o.neg()) }

    pub fn mul(self, o: Num) -> Res<Num> {
        let neg = (self.m < 0) != (o.m < 0);
        let e = self.e as i32 + o.e as i32;
        match self.abs().checked_mul(o.abs()) {
            Some(p) if p < ULIMIT => Num::build(neg, p, e),
            _ => Num::build_wide(neg, self.abs() as u128 * o.abs() as u128, e),
        }
    }

    pub fn div(self, o: Num) -> Res<Num> {
        if o.m == 0 {
            return Err(MErr::new(codes::DIVZERO));
        }
        if self.e == 0 && o.e == 0 && self.m % o.m == 0 {
            return Ok(Num { m: self.m / o.m, e: 0 });
        }
        // enough digits in the dividend for 18 or 19 in the quotient
        let k = 18 + digits(o.abs()) - digits(self.abs());
        let p = POW10[k.min(19) as usize] as u128 * POW10[(k - 19).max(0) as usize] as u128;
        let q = self.abs() as u128 * p / o.abs() as u128;
        Num::build_wide((self.m < 0) != (o.m < 0), q, self.e as i32 - o.e as i32 - k)
    }

    fn trunc(self) -> Num {
        match self.e {
            0.. => self,
            e if e < -18 => Num::ZERO,
            e => Num { m: self.m / POW10[-e as usize] as i64, e: 0 },
        }
    }

    pub fn int_div(self, o: Num) -> Res<Num> {
        if self.e == 0 && o.e == 0 && o.m != 0 {
            return Ok(Num { m: self.m / o.m, e: 0 });
        }
        Ok(self.div(o)?.trunc())
    }

    /// a # b = a - b * floor(a / b), each step cut to 18 digits.
    pub fn modulo(self, o: Num) -> Res<Num> {
        // Below 10^17 the cut quotient still shows that there is a fraction. Above, it may not, and then YottaDB does not
        // go to the next lower integer: -551180960334303761#4 is -1.
        if self.e == 0 && o.e == 0 && o.m != 0 && self.abs() < ULIMIT / 10 && o.abs() < ULIMIT / 10 {
            let r = self.m % o.m;
            return Ok(Num { m: if r != 0 && (r < 0) != (o.m < 0) { r + o.m } else { r }, e: 0 });
        }
        let q = self.div(o)?;
        let mut f = q.trunc();
        if q.m < 0 && f != q {
            f = f.sub(Num::ONE)?;
        }
        self.sub(f.mul(o)?)
    }

    pub fn pow(self, o: Num) -> Res<Num> {
        if self.m == 0 {
            return match o.m {
                0 => Ok(Num::ONE),
                1.. => Ok(Num::ZERO),
                _ => Err(MErr::new(codes::DIVZERO)),
            };
        }
        if o.e == 0 && o.m.abs() < 1_000_000 {
            return self.pow_int(o.m);
        }
        if self.m < 0 && o.e < 0 {
            return Err(MErr::new(codes::NEGFRACPWR));
        }
        let r = Num::from_f64(Num { m: self.m.abs(), e: self.e }.to_f64().powf(o.to_f64()))?;
        Ok(if self.m < 0 && o.e == 0 && o.m % 2 != 0 { r.neg() } else { r })
    }

    /// Repeated squaring from the lowest bit; a negative power starts from the already cut 1/x. The order matters for
    /// the last digits.
    fn pow_int(self, n: i64) -> Res<Num> {
        let mut x = if n < 0 { Num::ONE.div(self)? } else { self };
        let mut n = n.unsigned_abs();
        let mut z = Num::ONE;
        loop {
            if n & 1 == 1 {
                z = z.mul(x)?;
            }
            n >>= 1;
            if n == 0 {
                return Ok(z);
            }
            x = x.mul(x)?;
        }
    }

    /// Whole thousandths below a million. YottaDB keeps such values apart, which shows in how they become doubles.
    fn thousandths(self) -> Option<i64> {
        (self.e >= -3 && self.mag() <= 6).then(|| self.m * POW10[(self.e + 3) as usize] as i64)
    }

    /// Each nine-digit half is scaled on its own. The steps were fitted to YottaDB's answers (11,000 powers).
    fn to_f64(self) -> f64 {
        if let Some(t) = self.thousandths() {
            return t as f64 / 1000.0;
        }
        fn scale(mut d: f64, mut e: i32) -> f64 {
            while e > 0 {
                d *= 1e9;
                e -= 9;
            }
            while e < -9 {
                d /= 1e9;
                e += 9;
            }
            d / POW10[-e as usize] as f64
        }
        let (m, k) = (self.abs(), 18 - digits(self.abs()));
        let m = m * POW10[k as usize];
        let e = self.e as i32 - k + 9;
        let d = scale((m / 1_000_000_000) as f64, e) + scale((m % 1_000_000_000) as f64, e - 9);
        if self.m < 0 { -d } else { d }
    }

    /// `d` >= 0. Close to whole thousandths it becomes them; otherwise it is scaled to nine integer digits, which are
    /// one half, and nine more are taken from the rest. Fitted like `to_f64`.
    fn from_f64(mut d: f64) -> Res<Num> {
        if d.is_nan() || d >= 1e47 {
            return Err(MErr::new(codes::NUMOFLOW));
        }
        if d < 1e-44 {
            return Ok(Num::ZERO);
        }
        if d < 1e6 {
            let t = (d * 1000.0).round();
            if t != 0.0 && (d - t / 1000.0).abs() < 5.5e-16 * d {
                return Num::build(false, t as u64, -3);
            }
        }
        let mut e = -9;
        while d < 10.0 {
            d *= 1e5;
            e -= 5;
        }
        while d < 1e8 {
            d *= 10.0;
            e -= 1;
        }
        while d >= 1e16 {
            d *= 1e-5;
            e += 5;
        }
        while d >= 1e9 {
            d *= 0.1;
            e += 1;
        }
        let hi = d as u64;
        let lo = ((d - hi as f64) * 1e9) as u64;
        Num::build(false, hi * 1_000_000_000 + lo, e)
    }

    pub fn cmp(self, o: Num) -> Ordering {
        if self.e == o.e || (self.m < 0) != (o.m < 0) || self.m == 0 || o.m == 0 {
            return self.m.cmp(&o.m);
        }
        let mag = self.mag().cmp(&o.mag()).then_with(|| {
            // same magnitude: line the digits up at 18
            let full = |n: Num| n.abs() * POW10[(18 - digits(n.abs())) as usize];
            full(self).cmp(&full(o))
        });
        if self.m < 0 { mag.reverse() } else { mag }
    }
}

/// Decimal digits of `n` at the end of `buf`.
fn int_text(mut n: u64, buf: &mut [u8; 20]) -> &[u8] {
    let mut i = 20;
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            return &buf[i..];
        }
    }
}

/// Appends the digits of `i`.
pub fn push_int(i: i64, out: &mut Vec<u8>) {
    if i < 0 {
        out.push(b'-');
    }
    out.extend_from_slice(int_text(i.unsigned_abs(), &mut [0; 20]));
}
