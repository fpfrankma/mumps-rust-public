# How do you prove a rewrite behaves like the original?

MUMPS dates from 1966. It is a language and a database in one, and hospitals and banks still run on it. The best-known program written in it is
VistA, the hospital system of the US Department of Veterans Affairs: 36,070 routines, 4 million lines.

I rewrote the engine underneath in Rust. Writing it was the smaller half. The question that decides whether a rewrite is worth anything is
another one: **how do you know it does the same thing?** This is how I answered it. None of it is specific to MUMPS.

## 1. The original is the specification

Manuals say what a system should do. The people who depend on it depend on what it does, odd corners included. So YottaDB, an established
engine, was the judge for every question. It was only ever run, never opened: its source code stayed off limits. A script sends the same
program to both engines and compares what comes back, and the original's answers are saved as tests.

## 2. Use evidence you did not write

Tests written by the author of the code share the author's blind spots. These do not:

| Evidence | Result |
|---|---|
| The language's own validation suite | all 4,244 tests that the original passes |
| All of VistA through the compiler | the same 831 of 4.0 million lines rejected, with the same error at the same column |
| Random programs, made to be strange | 6,000 of 6,000 the same in the last run; the rare known differences are in the notes |
| Random calls of VistA's date, text and math libraries | 100,000 of 100,000 the same |

## 3. Run the real thing, and compare what it leaves behind

Scripted users sign on to VistA, edit records, print, and start background jobs, on both engines. All 2,921 screen lines are the same. The
screen is the easy part, though. Afterwards the databases are compared as well: 36,827 changed lines, all the same. A system can show the right
answer and store the wrong one.

## 4. Then run something nobody planned for

With all of that passing, I ran a program that had played no part in the work: a web server written in MUMPS, unchanged. It found two mistakes within
a day.

One of them is worth telling. In `W 5)` the bracket is an error, and both engines said so, with the same message at the same column. Four million
lines of VistA had confirmed that. But the original then drops the whole command, and mine still wrote the 5. Every test had asked *is the error the
same?* None had asked *what happens next?*

Moving to Linux was the same lesson again. Everything had passed on Windows. On Linux one small test program failed, but only some of the time. Linux
dates a new file a few milliseconds early, so a routine that a program had just written looked older than the program itself, and was taken for one that
had been there before.

## 5. Break it on purpose

- **The program:** 1,000 forced kills in the middle of writing. All 97,372 transactions that had been reported as saved were there, and whole.
- **The tests:** I made a loop over the database twice as fast by reading ahead, which is exactly the kind of change that returns stale data now
  and then. So I wrote a test with many threads, and it passed. Then I broke the code on purpose, and it *still* passed. It was a test that could not
  fail. The one in the repository now fails at once when that rule is broken.

A passing test says nothing until you have seen it fail.

## 6. Doubt the judge too, and write down what is left

In one run of 100,000 calls, two answers differed. I repeated those two calls 72 times, and the original gave my answer every time. The cause is
unknown, so the notes say that, with both calls.

They also list every known difference, and one thing I could not explain: 7 web answers that differed once, in a run that had not kept them, and
not again in 20,000 requests. A list like that is what lets somebody else decide whether to trust the rest.

## About the code

I built this with Claude, an AI model, writing most of the code. That made the method above more important, not less: nothing was accepted because it
looked right. It was accepted when it matched a system that people have relied on for decades.

The engine is a prototype and not for patient care. The numbers and the limits are in the [README](../README.md) and the `NOTES-*.md` files, the scripts
in `harness/`, except the runner for the validation suite, which has no license that allows quoting it.
