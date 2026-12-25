# Design

## Shape

| Crate | Holds |
|---|---|
| `m-value` | values, 18-digit decimals, subscript order, patterns, pure functions, error codes |
| `m-parse` | source to syntax tree (`ast.rs` is the contract with the interpreter) |
| `m-store` | globals, locks, transactions behind `trait Store`; keys read ahead for `$ORDER` (`ahead.rs`) |
| `m-run` | interpreter; `m-run/src/dev/` is devices and terminal |
| `m-sql` | read-only SQL over FileMan's files, only through `trait Store` |
| `m-cli` | the `m` program: direct mode, `-run`, options, several programs on one database |

- Interpreter first, no native compiler. Indirection and XECUTE build code at run time, so one is needed anyway. They parse with the same
  parser and are cached by text.
- Values are byte strings with exact decimal arithmetic, 18 digits like YottaDB. Never floating point, except where M asks for a fractional power.
- Jobs are threads in one process. Values (`Val`, trees) stay in one thread; only bytes cross.
- Recursion in the parser and interpreter must not overflow the stack: jobs run on threads with a big stack, with a proper M error at a depth limit.
- No panics on any input.

## What is right

1. YottaDB's behavior, asked by running it (`harness/oracle.py`). 2. The M95 standard where a suite test disagrees with YottaDB.

YottaDB's and Reference Standard M's **source is off limits** (AGPL): do not open, fetch or quote it. Their user manuals are fine. Do not paste
code of VistA or of the MVTS suite either; both are read from the git-ignored `reference/`.

No special case for a test, a routine or a file name. If you cannot match YottaDB, write it in `NOTES-<crate>.md` with an example.

## Checks against a live YottaDB

They need YottaDB in WSL's Ubuntu and, some of them, VistA's sources in `reference/vista-code` and its data in `reference/vista-m`. The scripts
look in `~/mrust`: an installation of YottaDB in `yottadb/`, and in `base/` a new database to copy for every question (`m.gld` and `m.dat`; made with
key size 1019, record size 32767, standard null collation, no null subscripts) with an empty file `ready` beside it.

- `python harness/oracle.py --cmd <m> -c '...'`: one question to both engines; differences are marked with `!`.
- `python harness/fuzz.py --n 2000 --seed N --cmd <m>`: random programs on both engines; differing ones are kept in `work/fuzz`.
- `python harness/tpfuzz.py --n 1000 --seed N --cmd <m>`: random programs with transactions.
- `python harness/xlf.py --n 100000 --seed N --cmd <m>`: random calls of VistA's own libraries.
- `python harness/vista.py session --shared --cmd <m>`: VistA on both engines, screens and data (needs `files`, `ydb` and `ours` once).
- `python harness/web.py --cmd <m>`, with `--vista` on top of VistA: a web server written in M on both engines, answers byte by byte.
- `python harness/leaks.py SEED COUNT --cmd <m>`: `--check --leaks` against what random routines change on YottaDB.
- `python harness/shrink.py work/fuzz/T1.m --cmd <m>`: makes a differing random program small.

Tests go in `crates/<crate>/tests/`, with YottaDB's answers saved as files next to the script that asked for them, so they run without YottaDB.
