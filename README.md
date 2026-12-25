# mumps-rust

A MUMPS (M) engine written from scratch in Rust: language, database, locks, transactions, jobs, devices and terminal. It runs existing M
routines unchanged, and is measured against YottaDB, whose behavior it follows. The largest program it has run is VistA, the hospital system
of the US Department of Veterans Affairs.

**This is a prototype. Do not use it for patient care or for data you cannot lose.**

## Results

Measured on 2026-12-24 on Windows 10, all on one build, against YottaDB r2.06 on the same PC.

| What | Result |
|---|---|
| MVTS 9.10, the M validation test suite | 4,244 of the 4,244 tests that YottaDB passes (the suite has 4,391) |
| VistA's 36,070 routines, compiled | the same 831 of 4.0 million lines rejected as by YottaDB, with the same error and column |
| VistA in use: 12 scripted sessions, then 3 terminals at once | 2,921 of 2,921 screen lines and 36,827 of 36,827 lines of changed data the same |
| Random calls of VistA's date, string and math libraries | 100,000 of 100,000 the same |
| Random M programs | 5,998 of 6,000 the same; the other two show one known difference |
| Random transaction programs | 3,000 of 3,000 the same |
| Forced kills of the store | 1,000 kills, 287,157 reported transactions, all there and whole |
| This repository's own M test programs | 219 of 227 the same; the other eight are explained in [NOTES-m-run.md](NOTES-m-run.md) |

The VistA sessions cover its setup, sign-on, FileMan (lookups, printing, a new file), the full-screen editor, ScreenMan forms, the browser,
menus, and background tasks with TaskMan. In the last one two users and TaskMan work on one database at the same time.

**Not tested:** Linux (it has never been built there), VistA's mail (MailMan) and its RPC broker, which the desktop programs use, more than
three users at once, and a power cut; the kills end the process, not the PC. 94 of VistA's data files, large code tables, were left out.

**Not there:** FIFO devices, LOCAL sockets, TLS, alias variables, ZBREAK and ZSTEP. Speed was not a goal yet: depending on the work it is
faster than YottaDB or a few times slower. The `NOTES-*.md` files list every known difference.

## Build and run

You need Rust; `rust-toolchain.toml` names the version. On Windows:

```
cargo build --release
target\release\m                                  a prompt, globals in memory only
target\release\m --db C:\data\test                a prompt with a database in that folder
target\release\m --routines examples -run HELLO   runs a routine
target\release\m --help
```

```
YDB>S ^PATIENT(1,"NAME")="ADA" W $O(^PATIENT("")),!
1
```

Several programs can use one database: the first one opens it, the others connect to it on this computer. `m --db FOLDER --server` keeps it open
without a program of its own, and `--stop` ends it. **Whoever can read the database's folder can run commands as the user who opened it**, so
do not share that folder.

## Tests

`cargo test --release` needs nothing else: YottaDB's answers are saved in the repository. The scripts in `harness/` compare with a live
YottaDB in WSL and with VistA's sources, which are not included. The runner for the MVTS suite is not included either, because the suite
has no license that allows quoting it.

## How it is built

| Crate | Holds |
|---|---|
| `m-value` | values, 18-digit decimals, subscript order, patterns, functions, error codes |
| `m-parse` | source text to syntax tree |
| `m-store` | globals, locks and transactions; an own log in front of [redb](https://github.com/cberner/redb) |
| `m-run` | the interpreter, devices and terminal |
| `m-cli` | the program `m`, and several programs on one database |

YottaDB was used only by running it and by reading its user manuals. Its source code was never opened. Error messages
have YottaDB's names, numbers and wording, as its running program shows them, because M programs read them.

## Related work

Two searches of GitHub, GitLab, crates.io and the web on 2026-12-24 found one other M engine in Rust, `rumps`, announced by
[ferrumps](https://ferrumps.github.io/). Its source was not public that day, so there is no comparison here. Established engines are
[YottaDB](https://yottadb.com/), GT.M, InterSystems IRIS and Reference Standard M.

## License

Apache-2.0, see [LICENSE](LICENSE). Not affiliated with YottaDB LLC, InterSystems or the Department of Veterans Affairs.
