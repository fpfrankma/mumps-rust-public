# mumps-rust

A MUMPS (M) engine written from scratch in Rust: language, database, locks, transactions, jobs, devices and terminal. It runs existing M
routines unchanged, and is measured against YottaDB, whose behavior it follows. The largest program it has run is VistA, the hospital system
of the US Department of Veterans Affairs.

The only published Rust engine I could find that runs MUMPS programs, as of December 24, 2026. It runs the VA's VistA, and its output matched
YottaDB's in scripted test sessions.

**This is a prototype. Do not use it for patient care or for data you cannot lose.**

## Results

Measured on December 24 and 25, 2026, on Windows 10, against YottaDB r2.06 on the same PC, with commit `2774054`. The engine has changed since
then only in how it dates routines that a program writes right after its start. Two rows are one build older: the kills, and the large SQL comparison,
which was repeated with 2,000 fields and 200 queries.

| What | Result |
|---|---|
| MVTS 9.10, the M validation test suite | 4,244 of the 4,244 tests that YottaDB passes (the suite has 4,391) |
| VistA's 36,070 routines, compiled | the same 831 of 4.0 million lines rejected as by YottaDB, with the same error and column |
| VistA in use: 12 scripted sessions, then 3 terminals at once | 2,921 of 2,921 screen lines and 36,827 of 36,827 lines of changed data the same |
| Random calls of VistA's date, string and math libraries | 100,000 of 100,000 the same (in a run just before, YottaDB gave two answers that it did not repeat) |
| Random M programs | 6,000 of 6,000 the same; earlier runs found about one in 3,000 where the two report different errors of one line |
| Random transaction programs | 3,000 of 3,000 the same |
| Forced kills of the store | 1,000 kills, 97,372 reported transactions, all there and whole |
| `m --check`, errors in VistA's 36,070 routines | the same 863 as YottaDB reports, at the same places |
| `m --sql`, against FileMan running on YottaDB | 10,000 of 10,000 random fields and 1,000 of 1,000 random queries the same |
| [M-Web-Server](https://github.com/shabiel/M-Web-Server), a web server written in M, unchanged, also on top of VistA | 162 of 162 answers the same, byte for byte apart from the time and process numbers |
| `m --check --leaks`, against what random routines really change on YottaDB | 2,970 calls, nothing missed |
| This repository's own M test programs | 219 of 227 the same; the other eight are explained in [NOTES-m-run.md](NOTES-m-run.md) |

The VistA sessions cover its setup, sign-on, FileMan (lookups, printing, a new file), the full-screen editor, ScreenMan forms, the browser,
menus, and background tasks with TaskMan. In the last one two users and TaskMan work on one database at the same time.

**On Linux** (Ubuntu 24.04 in WSL) it builds from the same sources and passes the same tests. Also run there: 150 forced kills with 49,254 reported
transactions, all there and whole; a scripted terminal session, byte for byte the same as YottaDB's; and 1,000 random programs, 999 the same and one
known difference. The table above is from Windows.

**Not tested:** VistA on Linux, VistA's mail (MailMan) and its RPC broker, which the desktop programs use, more than
three users at once, and a power cut; the kills end the process, not the PC. 94 of VistA's data files, large code tables, were left out.

**Not there:** FIFO devices, LOCAL sockets, TLS, alias variables, ZBREAK and ZSTEP. Speed was not a goal yet: depending on the work it is
faster than YottaDB or a few times slower. The `NOTES-*.md` files list every known difference.

## Build and run

You need Rust; `rust-toolchain.toml` names the version. On Linux you also need a C linker (`gcc`), and the program is `target/release/m`. On Windows:

```
cargo build --release
target\release\m                                  a prompt, globals in memory only
target\release\m --db C:\data\test                a prompt with a database in that folder
target\release\m --routines examples -run HELLO   runs a routine
target\release\m --check FOLDER                  lists the errors in routines without running them
target\release\m --check --leaks FOLDER          also the variables that a routine changes without NEW
target\release\m --db FOLDER --sql "SELECT ..."  read-only SQL over VistA's files
target\release\m --help
```

```
YDB>S ^PATIENT(1,"NAME")="ADA" W $O(^PATIENT("")),!
1
```

`--sql` finds its tables in FileMan's own dictionary, so nothing has to be described first. It takes one table per query and never writes.
How it works, how it was tested and what it cannot do: [docs/SQL.md](docs/SQL.md).

`--check --leaks` follows calls within a routine: a helper may change what its callers have NEWed. `;ZEXCEPT: X,Y` in a comment marks variables
that are changed on purpose.

Several programs can use one database: the first one opens it, the others connect to it on this computer. `m --db FOLDER --server` keeps it open
without a program of its own, and `--stop` ends it. **Whoever can read the database's folder can run commands as the user who opened it**, so
do not share that folder.

## Tests

How the comparison with YottaDB was set up, what it missed at first and what is still unexplained: [docs/VERIFICATION.md](docs/VERIFICATION.md).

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
| `m-sql` | read-only SQL over FileMan's files |
| `m-cli` | the program `m`, and several programs on one database |

YottaDB was used only by running it and by reading its user manuals. Its source code was never opened. Error messages
have YottaDB's names, numbers and wording, as its running program shows them, because M programs read them.

## Related work

As of December 24, 2026, from searches of GitHub, GitLab, crates.io and the web: [ferrumps](https://ferrumps.github.io/) has announced an M
engine in Rust; no code was published as of that date. The ideas for `--check` and `--sql` came from its
announcement. [ngua/rumps](https://github.com/ngua/rumps) is a MUMPS-style database in Rust that
does not run M programs. The idea for `--check --leaks` came from
[mumps-debug](https://github.com/jewuma/mumps-debug), which has such a check for VS Code. Established engines are
[YottaDB](https://yottadb.com/), GT.M, InterSystems IRIS and Reference Standard M.

## License

Apache-2.0, see [LICENSE](LICENSE). Not affiliated with YottaDB LLC, InterSystems or the Department of Veterans Affairs.
