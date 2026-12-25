# m-value notes

Checked against YottaDB r2.06 (`$ZVERSION` "GT.M V7.1-002 Linux x86_64") in M mode, through `harness/oracle.py`.
Questions and answers: `crates/m-value/tests/data/`, written by `tests/gen/gen_*.py`, replayed by `tests/oracle.rs`.

## For callers

- `set_extract` and `set_piece` cannot fail. A result longer than `MAX_STRING` is cut soon after it, so check the length
  and raise MAXSTRLEN. The same goes for concatenation.
- Turn an i64 of unknown size into a value with `Val::from(i64)`, not `Val::Int(i)`: numbers have 18 digits at most (the
  crate's documentation shows why). Use `Val`'s own `add`, `mul` and so on: small integers take the fast path there.
- `==` on two `Val` is M's `=`. It compares text and does not allocate.
- `MErr::with` fills one hole of the message; an error with more holes needs `MErr { code, args }`.
- `pattern::parse` stops at the first byte that cannot belong to the pattern and says how far it got. What follows is for
  the caller to judge (`"a"?1A)`, INDEXTRACHARS under indirection).
- A `Pattern` that did not come from `pattern::parse` (m-parse has its own reader) needs one call of `Pattern::joined` before
  `matches`, on the whole pattern. Without it `"aaaaa"?2.(2L)` is false, while YottaDB says true.
- No encoded subscript starts with 00 or FF, and none is a prefix of another.

## YottaDB habits that are copied on purpose

- Digits after the 18th are cut, never rounded. `#` works on the cut quotient, so `-551180960334303761#4` is -1.
- `"aaaaa"?2.(2L)` is true: a repeated group without a maximum forgets the length of its single item (see `pattern.rs`).
- `$PIECE` counts in 32 bits that wrap around: `$P("a,b,c,d",",",2,-2147483648)` is "b,c,d".
- `$JUSTIFY` and `$FNUMBER` with decimals raise MAXSTRLEN from 1,048,511 characters on, 65 before the string limit.
- `$QLENGTH` and `$QSUBSCRIPT` accept `1.` and numbers of any length, which are not canonical elsewhere.

## Differences from YottaDB

- **Powers with a fractional exponent, on Windows.** YottaDB uses the C library's `pow`, and so does Rust's `powf`; the two
  libraries differ now and then in the last bit. `8**3.305` is 965.411364780277729 here and 965.411364780277252 in
  YottaDB. Rate: about 1 or 2 of 2,300 random cases. Each miss looked at was such a bit, seen by asking glibc the same
  question. A build on Linux with glibc should agree; that has not been run. Whole exponents below a million are exact.
- **Pattern codes without a meaning** (B, D, F to K, M, O, Q to T, V to X). `"a"?1B` is PATNOTFOUND in YottaDB; here it is
  just false. YottaDB raises the error only if the match gets that far, and `matches` has no way to report one. For Q its
  answer even depends on the patterns used before: PATNOTFOUND in a new process, later sometimes plain false.
  m-parse refuses these codes with PATCLASS, while YottaDB accepts a routine with `"a"?1B` and fails when it runs it.
- **Size of a pattern.** YottaDB raises PATMAXLEN for about 50 items or a literal of about 3,945 characters. Here only
  groups inside groups are limited, to 50.
- **Groups with a count of zero** inside a repeated group: `"aaaaa"?1.(0(4L)4L)` is true in YottaDB and false here.
- **Time.** YottaDB gave no answer within 100 seconds to one random pattern of nested groups on 60 characters. Here a
  similar one takes 0.05 seconds on 20,000 (debug build, see `hostile_patterns_end_soon`).
- The message table holds the 279 codes that seemed useful, not all of YottaDB's 1,552. Add names to `NAMES` in
  `gen_err.py` and run it, or add lines after `</generated>` in `err.rs`.
