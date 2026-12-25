//! Rough speeds: `cargo test --release -p m-value --test speed -- --ignored --nocapture`.
use m_value::{func, pattern, subs, Val};
use std::hint::black_box;
use std::time::Instant;

fn time(what: &str, mut f: impl FnMut()) {
    const N: u32 = 2_000_000;
    // the best of a few runs: other programs share this machine
    let best = (0..5).map(|_| {
        let t = Instant::now();
        (0..N).for_each(|_| f());
        t.elapsed()
    });
    println!("{:>7.1} ns  {what}", best.min().unwrap().as_nanos() as f64 / N as f64);
}

#[test]
#[ignore = "a measurement, not a check"]
fn speed() {
    let (i, j, s, x, y, w) = (Val::Int(1234), Val::Int(7), Val::str(b"1234"), Val::str(b"12.75"), Val::str(b"3.1"), Val::str(b"SMITH,JOHN"));
    let big = Val::Int(123456789012345678);
    macro_rules! t {
        ($what:literal, $e:expr) => {
            time($what, || {
                let _ = black_box($e);
            })
        };
    }
    t!("integer + integer", black_box(&i).add(black_box(&j)));
    t!("integer < integer", black_box(&i).cmp_num(black_box(&j)));
    t!("string \"1234\" + integer", black_box(&s).add(black_box(&j)));
    t!("12.75 + 3.1, both text", black_box(&x).add(black_box(&y)));
    t!("12.75 * 3.1, both text", black_box(&x).mul(black_box(&y)));
    t!("integer / integer, 18 digits", black_box(&i).div(black_box(&j)));
    t!("18 digits * 18 digits", black_box(&big).mul(black_box(&big)));
    t!("integer # integer", black_box(&i).modulo(black_box(&j)));
    let mut o = Vec::with_capacity(64);
    let mut key = |v: &Val| {
        o.clear();
        subs::encode_one(v, &mut o);
        o.len()
    };
    t!("key of an integer", key(black_box(&i)));
    t!("key of a name", key(black_box(&w)));
    let (k, m) = (subs::encode(&[i.clone()]), subs::encode(&[w.clone()]));
    t!("integer from a key", subs::decode_one(black_box(&k)));
    t!("name from a key", subs::decode_one(black_box(&m)));
    let p = |t: &[u8]| pattern::parse(t).unwrap().0;
    let (n, ssn, any) = (p(b"1.N"), p(b"3N1\"-\"2N1\"-\"4N"), p(b".E1\",\".E"));
    t!("\"1234\"?1.N", pattern::matches(black_box(&n), b"1234"));
    t!("\"123-45-6789\"?3N1\"-\"2N1\"-\"4N", pattern::matches(black_box(&ssn), b"123-45-6789"));
    t!("\"SMITH,JOHN\"?.E1\",\".E", pattern::matches(black_box(&any), b"SMITH,JOHN"));
    let line = b"SMITH,JOHN^M^2450101^123 MAIN ST^^BOSTON^25^02110";
    t!("$PIECE, the sixth", func::piece(black_box(line), b"^", 6, 6));
    t!("$TRANSLATE to upper case", func::translate(black_box(b"Smith,John"), b"abcdefghijklmnopqrstuvwxyz", b"ABCDEFGHIJKLMNOPQRSTUVWXYZ"));
    t!("$FNUMBER(,\",\",2)", func::fnumber(black_box(&x), b",", Some(2)));
}
