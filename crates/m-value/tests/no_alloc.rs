//! What the interpreter does most must not touch the allocator.
use m_value::{func, pattern, subs, Val};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local!(static COUNT: Cell<usize> = const { Cell::new(0) });
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l) }
}
#[global_allocator]
static A: Counting = Counting;

fn allocations(what: &str, f: impl FnOnce()) {
    let before = COUNT.with(Cell::get);
    f();
    let n = COUNT.with(Cell::get) - before;
    assert_eq!(n, 0, "{what} allocates {n} times");
}

#[test]
fn hot_paths_do_not_allocate() {
    let (i, j, s, f, t) = (Val::Int(12), Val::Int(-5), Val::str(b"17"), Val::str(b"1.5"), Val::str(b"abc"));
    allocations("arithmetic", || {
        for (a, b) in [(&i, &j), (&s, &i), (&f, &s), (&i, &f), (&t, &i)] {
            let _ = (a.add(b), a.sub(b), a.mul(b), a.div(b), a.int_div(b), a.modulo(b), a.pow(&i));
            let _ = (a.cmp_num(b), a == b, a.truth(), a.int(), a.plus(), a.minus(), subs::sorts_after(a, b));
        }
    });
    let mut key = Vec::with_capacity(100);
    allocations("keys", || {
        for v in [&i, &j, &s, &f, &t] {
            subs::encode_one(v, &mut key);
        }
    });
    allocations("numbers from keys", || {
        let mut at = 0;
        for _ in 0..4 {
            at += subs::decode_one(&key[at..]).1;
        }
    });
    // a longer literal after a range, as in `.E1"ab"`, does need a list of places
    let cases: [(&[u8], &[u8]); 6] = [(b"1.N", b"12345"), (b"3N1\"-\"4N", b"555-1234"), (b"1A.AN", b"abc123"), (b"1U.7UN", b"DPTLK"), (b"1\"^\"1.E", b"^DPT"), (b"1.3N1\".\"1.2N", b"98.6")];
    for (p, s) in cases {
        let (q, _) = pattern::parse(p).unwrap();
        allocations("pattern", || assert!(pattern::matches(&q, s)));
    }
    allocations("text functions", || {
        assert_eq!(func::piece(b"a^b^c", b"^", 2, 2), b"b");
        assert_eq!(func::pieces(b"a^b^c", b"^"), 3);
        assert_eq!(func::extract(b"abc", 2, 3), b"bc");
        assert_eq!(func::find(b"abc", b"b", 1), 3);
        assert_eq!(func::ascii(b"abc", 1), 97);
    });
}
