# Notes from the interpreter (m-run)

What differs from YottaDB r2.x as the oracle runs it. "Test" names a program in `crates/m-run/tests/m` that shows it; its `.out` file
is YottaDB's, and `known.txt` lists it, so that `cargo test` fails only for new differences. Everything here was seen, not guessed, unless it says so.

## Differences that a program could notice

- **Aliases** are not there: `S *Y=X`, `K *X`, `ZWRITE` of alias containers, `$ZAHANDLE`. The parser reads them, we raise VAREXPECTED.
- **Stack depth.** STACKCRIT comes at 8000 levels, in YottaDB when its stack is full (2405 levels of a plain DO with the default size). Test errquit1.
- **Strings and nodes.** A global node may hold 1 MB. The oracle's database has a record size of 32767 and raises REC2BIG; that is a setting of
  the database file, ours has none. NULSUBSC, GVSUBOFLOW and the like name our database (`mumps.dat`), not YottaDB's file.
- **Object files** do not exist, so we cannot know whether a routine has been compiled already, which is when YottaDB says what is wrong with
  its lines. Files from before the start of `m` count as compiled: nothing is said until such a line runs. Files changed while `m` runs are
  reported once per process and version, as in YottaDB. `M_MESSAGES=1` in the environment turns the messages on for all files, `-NOWARNING` in
  $ZCOMPILE turns them off. ZCOMPILE always checks and reports; it writes nothing, and does not refuse unknown options (YottaDB: CLIERR).
  $ZCSTATUS after ZCOMPILE of a missing file differs.
- **Transactions and error traps** do what YottaDB does as far as we know, odd as some of it is (the comments in trap.rs and tran.rs say
  where). What we cannot compare, because YottaDB breaks: a second TRESTART from a trap that was entered with GOTO after the first restart
  (it crashes with signal 11), and a trap whose own text begins a transaction and then ends or does a GOTO (it hangs). We go on normally.
- **A pattern code that does not exist** (`"a"?1A.B`) is false in YottaDB if the text cannot match anyway; written in a program or in XECUTE we
  sometimes raise PATNOTFOUND or fail to compile. Test patnf1.
- **Errors in constant expressions** inside XECUTE text (`$ZCO("a","UTF-8","M")`, `1/0` in some places) come when the text is compiled in one
  engine and when it runs in the other. Test zdate2.
- `$D(@"X"@(5,U))` with U undefined is 0 in YottaDB, LVUNDEF here. Test gapmisc1.
- `$T(+-1)`, written like that, is the routine's first line in YottaDB, and TEXTARG here; with -1 in a variable both say TEXTARG. Test text3.
- Global references with an environment (`^|"x"|H(1)`) use the one database; the environment is evaluated and ignored.
- Structured system variables are read-only, as the standard has them; YottaDB has none at all.
- `$ZYERROR` is stored but not called. `$ZYSQLNULL`, ZSHOW "G" and "R" (statistics, routine digests) give fixed or empty results.
- ZBREAK, ZSTEP, ZEDIT, ZHELP, ZRUPDATE and ZTRIGGER are accepted and do nothing.
- JOB starts a thread, not a process: the system's tools do not see it, and all jobs end with the program that has the database open. Several
  separate programs can share a database; see "Several programs on one database" in NOTES-dev.md.
- JOB on Windows: a folder given as INPUT is not refused, and as OUTPUT it gives ENO13 where Linux gives ENO21.

## Differences in which of two errors comes first
Both engines raise an error; YottaDB another one than we.
- `(1_U1)_(1/0)`: LVUNDEF in YottaDB, but DIVZERO for `1_U1_(1/0)`. The syntax tree does not keep the parentheses. Test cmdorder2.
- `W a&b_$$F(c,$S(..))`: the parts of the concatenation run in another order.
- `(UU+1=UU)!^G(X)`: which mention of the same undefined variable was meant decides whether ^G is touched.
- A half made reference (`^G(1,U)` leaves $REFERENCE at `^G(1)`) with `$$` among its subscripts.
- `D @A@(U)` with U undefined and the label missing or without parameters: LVUNDEF here.
- SET of several targets with an undefined delimiter and an empty range of pieces; an error inside a pattern's text next to another error.
- In a skipped operand (`0&...`, `1!...`) an overflowing literal raises NUMOFLOW in YottaDB, not here: `0&"1E212AB"`, or as argument of $EXTRACT or $ASCII. (Unknown functions,
  other literals and the rest of the operand are treated as YottaDB does.)
- After an overflowing number made of literals (`S B=("1E2"_123456789012345678!10]]Y)#10!0`), YottaDB raises NUMOFLOW and has already set B to 0.
- `S (@X,Y)=1` with X="^G(1,U)" and U undefined leaves $REFERENCE as it was; YottaDB has `^G(1)` in it. With one target we do the same as YottaDB.
- `S ^(U,1/0)=$I(Z)`: LVUNDEF in YottaDB, DIVZERO here. `M ^(U)=^G(1)` and `S (^(U),B)=$D(^G(1))` with no last reference: LVUNDEF, here GVNAKED.
- `S ^G(U)=X&$D(^(1))` with U undefined and nothing that `^(1)` could continue: two errors in one line. YottaDB reports GVNAKED, we LVUNDEF. Without the
  `&` both say GVNAKED. Found by `fuzz.py`, seed 8101, one program of 3000.
- `$Q(C)']C` with C undefined gave MAXSTRLEN in one random program (seed 801) on YottaDB; we say LVUNDEF. Looks like a slip of YottaDB's.
- The last reference (which `^(...)` continues) after an expression with a `!` or `&`, a global and a function call is YottaDB's now, see
  order.rs. Two cases are not: `$INCREMENT` of a global inside the condition with a $SELECT behind it (`(X!$I(^Z(1)))_$S(1:^Z(2),1:0)` leaves
  `^Z(1)` in YottaDB, `^Z(2)` here), and an argument with such a condition of its own (`(X!^Z(1))_$E("abc",$$F()+(0!^Z(2)))`).
- `S A(1)=A(1)_$$F()` where F kills A(1): LVUNDEF in both, but YottaDB's message names no variable.
- An empty subscript that raised NULSUBSC and was not the last one (`$G(^Z("",0))`), then a half made reference (`$G(^H(0,U))` with U
  undefined), then `^(100)`: YottaDB raises NULSUBSC again, although `^H(100)` has no empty subscript. Here it is `^H(100)`. Found by
  `fuzz.py`, seeds 7101, 7201 and 7202, one program of 3000 each. Without the first error, or without the half made reference, both engines do the same.
- `$QUERY` of locals around a node with `""` as subscript.
- Powers with a fraction (`7**1.5`) differ now and then in the last digit on Windows, see NOTES-m-value.md.

## Differences in what a prompt shows
- After QUIT in an error trap YottaDB names a place in the calling routine where execution never was (`T+5^T1`); we keep the place of the call.
- An error in the text of an indirection typed at the prompt is not repeated with a mark under it.

## For other crates

### m-parse
- `S @"A=1,"`: YottaDB says VAREXPECTED, parse_args says EXPR. Tests ind5, ind8.
- `D @X@(1,2)` arrives as `Arg::Ind($NAME(@X@(1,2)))`, which is not what DO means: X may be `LABEL^ROUTINE`. m-run takes it apart again
  (`Lower::called`); a node of its own would be cleaner.

### mlib
- `%RSEL` gives `./` as the folder for `.` in $ZROUTINES; YottaDB's gives the whole path.
- `%PEEKBYNAME` knows one field, `node_local.ref_cnt`: how many programs and jobs have the database open. VistA asks for it at sign-on. The number
  comes from `$VIEW("JOBCOUNT")`, which YottaDB does not have. Other fields give an error.

## A web server written in M

[M-Web-Server](https://github.com/shabiel/M-Web-Server) (Apache-2.0, commit 6c7d140) runs unchanged. `harness/web.py` starts it on YottaDB and here
and compares the answers byte by byte:

- **Alone:** 55 of 55 requests the same: pages, files, JSON in and out, errors, HEAD, OPTIONS, several requests on one connection, a body in parts.
- **On two fresh VistA copies (`--vista`):** 107 of 107 the same: its FileMan file installed by its own setup, FileMan records and indexes,
  VistA's remote procedures after signing on, wrong codes, and the lockout after too many of them. The server's globals are the same afterwards.
- Eight clients at once: 328 requests, no answer unlike the one that a single client gets, on both.
- Hidden before comparing: the Date line, process numbers, folders, the database file's name, FileMan's random "please wait" text.
- To zip its answers the server calls `/bin/sh` and `gzip`. On Windows start it with its own switch: `D job^%webreq(9080,"","","",1)`.
- Unzipped, the server has a flaw that shows on YottaDB too: behind an answer kept in ^TMP it goes on with whatever comes next in ^TMP. With many
  clients that can be another job's data, which that job is just deleting: GVUNDEF, and the connection closes without an answer. In about 20,000 requests
  here it happened 8 times, on YottaDB 4 times in 4,600.
- Not explained: in one run, before the test kept such answers, 7 of 160 answers under load had other contents than expected. None in the 20,000
  requests since. The store was tested for it on its own, see `many_at_once` in NOTES-m-store.md.
- Every answer starts the program `date` and waits one second for it. On a full Windows PC that is not always enough; then the Date line is empty.
- A job here is a thread of the program that has the database open. So the program that starts the server stays until the server is stopped
  (`D stop^%webreq`), unless there is an `m --server` for the database.
- This found two mistakes of ours: the missing `%PEEKBYNAME`, and that a command followed by something that does not belong there still ran
  (`W 5)` wrote 5; YottaDB drops the whole command). Both are corrected.

## Speed
Release build, against YottaDB in WSL on the same PC (milliseconds, one run each, PC in use):

| | ours | YottaDB |
|---|---|---|
| `F I=1:1:10000000 S X=X+1` | 380 | 548 |
| 1 million `S A(I)=I` | 200 | 182 |
| $ORDER over 1 million local nodes | 282 | 167 |
| 300,000 local nodes with text subscripts | 626 | 881 |
| 1 million `$$F(I)` | 275 | 178 |
| 1 million $PIECE | 194 | 55 |
| 500,000 XECUTE of one text | 53 | 84 |
| 500,000 `@N` | 141 | 114 |
| 200,000 global SET | 214 | 288 |
| $ORDER and read of 200,000 global nodes | 220 (374 before keys were read ahead) | 58 |
| $ORDER alone over 200,000 global nodes | 131 (262 before) | 31 to 53 |
| 1 million DO of a label | 101 | 95 |
| 300,000 times four string functions | 272 | 204 |
| 200,000 `S X=X_"x"` | 10 | 5 |
| 200,000 `S X=X_Y_","` | 27 | 16 |
| 200,000 `S A(1)=A(1)_"x"` | 14 | 25 |
| 200,000 `S X=X_$$F("x")` | 60 | 41 |
| 200,000 `S $E(X,I)="y"` in 200,000 characters | 18 | 1415 |
| 20,000 `S Y=X,Y=Y_"a"` with X of 100,000 characters | 46 | 8806 |
| 10,000 `S $P(X,"^",I)=I` | 396 | 175 |

The two rows with global nodes: best of several runs on 2026-12-25, nodes in the database file.

Strings from 256 characters on get room to grow when something is appended to them or changed with SET $EXTRACT (`Val::Buf` in m-value). They
are changed in place if no other variable holds the same string. SET $PIECE still makes a new string each time.

## Tests
- `cargo test -p m-run --test programs`: programs in `tests/m`, expected output by `tests/make_expected.py` (asks YottaDB, `--show` only prints).
- `cargo test -p m-cli`: devices, program starts, the prompt, terminal sessions; see NOTES-dev.md.
- 219 of 227 programs in `tests/m` give YottaDB's output (2026-12-24). The other 8 are cmdorder2, errquit1, gapmisc1, ind5, ind8, patnf1,
  text3 and zdate2.
- On the build of 2026-12-25: `fuzz.py` seeds 8201 and 8202, 6,000 of 6,000; `tpfuzz.py` seed 41, 3,000 of 3,000. Differences seen before in one of
  3,000 programs remain, see above.
- `xlf.py`, seed 9001: 99,998 of 100,000, then 100,000 of 100,000 with the same calls. The two were `$$WITHIN^XLFDT("40'","2990210")` and
  `$$WITHIN^XLFDT("40D","3020124.1")`. YottaDB answered 0 that one time, and 1, like ours, in 72 repeats: alone, and with the same calls before them.
  The cause is unknown.
- MVTS part VV4TP: YottaDB itself fails 20 of the 57 tests. They compare a trace of two or three jobs that run at the same time, and which of
  those traces are the same as YottaDB's changes from run to run (13, 12 and 11 in three runs). Not looked into further.
