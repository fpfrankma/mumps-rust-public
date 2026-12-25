# m-parse: numbers, conventions, open ends

Oracle: YottaDB r2.06 in M mode. "Agree" means the same errors at the same columns as its compiler lists.

## Numbers (2026-12-24)

| What | Result |
|---|---|
| VistA, 36,070 files, 4,026,700 lines | YottaDB rejects 831 lines in 202 files; we reject the same 831, same error and column. All 863 messages agree, 4 missing labels included |
| Files and lines without any error | 35,866 of 36,070 files, 4,025,865 of 4,026,700 lines |
| Conformance suite, 713 files, 37,846 lines | 22 rejected lines in 4 files, all 22 agree |
| Single lines, every command, function and variable in many shapes | 13,760 of 13,771 agree (`tests/lines.rs`; the 11 are listed there) |
| Damaged real lines (`tools/fuzz.py`, seeds 31 to 35, 1 to 5 injuries each) | 74,982 of 74,984 agree. 16 more crash YottaDB's compiler and were left out |
| Names: all 3,747,198 words of up to four letters as command, function, variable | all agree (`cargo test --release -- --ignored`) |
| No panic: 300,000 damaged lines, debug build with overflow checks; 10,000-fold nesting | passes |
| Speed, release, one thread, all of VistA | 6 to 8 s, 526,000 to 626,000 lines/s, 21 to 25 MB/s |

There are no known gaps left: `F @X=1:1:3` and `D F(.@X)` are nodes now and count as normal lines.

## Remaining differences

None occurs in VistA or the suite.

1. Constant `$CHAR`, `$EXTRACT`, `$ASCII` and `$PIECE` are not worked out by the parser. YottaDB ignores one stray token behind a constant
   false IF and everything behind a GOTO that always jumps; we do that for literals, operators, `$SELECT` and patterns only. 9 of the 11 lines.
2. `S X=$S($ZFOO:1,+)`: behind an unknown function as the whole condition, YottaDB keeps quiet about an EXPR error. We report it too.
3. `G A:1"a` and the column in `O 1::::"A"`.
4. Calls in a branch of `$SELECT` that can never be taken, `$S(0:$$NO,1:2)`, are checked for missing labels; YottaDB does not look.
5. Depth: we give STACKOFLOW beyond 300 nested parentheses, calls or indirections, or 2,000 operators or signs in one expression. YottaDB still takes 1,000 of
   each. No line of VistA comes near.
6. `L |env|A`: a *local* name with an environment. The environment is checked and dropped, as the tree has no place for it.
7. Not tried: MAXARGCNT for a chain of more than about 255 `_`, PATMAXLEN.

YottaDB's compiler never ends on ` G A:1 "a` and dies on a few lines such as ` I $L($QQ)) D`. The tools give it a limit of processor time and leave such
lines out.

## What the interpreter must know

Errors
- A bad command becomes `CmdKind::Error(code)` without postcondition, and nothing follows it on the line. The commands in front stay and run.
- An error anywhere in a FOR replaces the outermost FOR. QUITARGUSE is such an error.
- An error behind a constant false IF replaces that IF: `I 0 W 1 W +` raises.
- `Expr::raise(code)` is an expression that raises when it is evaluated (`raises()` reads it): unknown functions and variables, numbers that are too
  large, SET or NEW of a special variable that forbids it, device parameters, and whatever is wrong behind `@x@(`.
  - SET target: `from` is the raise. `N $H`: `NewArg::Ind(raise)`. Device parameter: `DevParam { key: None, val: raise }`, the rest of its list is dropped.
  - `ZFOO:c`: `Cmd { cond, Error(INVCMD) }`.
- XECUTE text or an argument indirection with a hard error runs nothing at all: `parse_commands` and `parse_args` give `Err`.
- YottaDB's optimiser shows in two places we do not copy: `W 1,$ZFOO,2` writes `12` before the error, and `1!$ZFOO` raises although `A!$ZFOO` with
  A=1 does not.

Indirection
- `F @X=...` is `ForInd`. The text must name a local variable, with or without subscripts: VAREXPECTED for a global, INDEXTRACHARS for `A+1`. It is
  read once, when the FOR begins.
- `.@X` is `Actual::ByRefInd`. The text must name a local variable *without* subscripts: `A(1)` is INDEXTRACHARS, and so is every `.@X@(1)`,
  although the compiler takes it. Look at `subs`.
- `D @X:c`, `G @X:c`: `Arg::One` whose label is `NameRef::Ind`, and that text is a whole argument. `D @X`: `Arg::Ind`.
- `@X@(1)` as a whole argument is `One` with `Var::Ind` in WRITE, IF, HANG, XECUTE and KILL. Elsewhere it is `Arg::Ind` of a `$NAME` call, whose value is the text.
- `O d:@X` is `DevParam { key: None, val: Some(Var::Ind) }`; read the text with `parse_params("OPEN", text)`.
- Text of a pattern: `parse_pattern_text`. It is joined already.

Forms without a node of their own
- Aliases are `Fn("*", [Var])`: SET target `Target::Ind` of it, KILL `Var::Ind` of it (no argument: `K *`), QUIT `Quit(Some(it))`.
- `D &p.f(1)`: a `Call` whose label is `NameRef::Ind(External)`.
- `B "x":c`, `TRO 1,2`, `TS a,b`, `ZG a,b`: one command for each argument. BREAK's two conditions are joined with `AndIf`.
- `ZWR $H`: `Pattern("$HOROLOG")`; ranges, patterns and `*`: `Pattern(raw text)`.
- ZBREAK, ZPRINT: entry references are `Expr::Text`, `-ref` is `Un(Minus, ..)`, `-*` is minus the text "*". ZSTEP: the word in full, then the action.
- ZSHOW is `[codes, destination as Var, level]`. ZSHOW, ZEDIT, ZHELP, ZLINK and ZBREAK may leave out the first part (`None`).
- `J ::5`: a call without label and routine.

Dialect
- YottaDB r2.06 has no `&&`, `!!` or `^$JOB` and refuses them, so we do too. `m_parse::EXTENSIONS` turns them on.
- `'=]`, `'[]`, `'<]`, `'>]`, `'&]`, `'!]` and `'?]` all mean `']`.
- `"a"?1B` compiles; PATNOTFOUND belongs to the moment the match runs, and `pattern::matches` cannot report it yet, as it gives only true or false.

## Variables changed without NEW (`leaks.rs`, `m --check --leaks`)

Names every variable that a routine changes for whoever calls it, at the command that does it. The rules are at the top of `leaks.rs`.

- `harness/leaks.py` tests it against what really happens: random routines run on YottaDB with every variable set before each call. 2,970 calls
  (seeds 11, 12, 13): nothing missed; without conditions exactly the variables that YottaDB changed; with conditions 631 calls where the check
  names more than changed that time, which is what "may change" means.
- The first version took a NEW behind an IF for granted and missed 4 of 600. Now it counts for the rest of its line only.
- Results passed back in variables are normal in old M code, so there it names a lot: 479,267 in VistA's 36,070 routines, about 13 each, in 24 s. It
  is meant for the routine one is working on. `;ZEXCEPT: A,B` in a label's lines says that A and B are meant; 108 of VistA's routines have that comment.
- In M-Web-Server it finds, among others, `NODE` in LISTER^%webapi, `J` in ^%webhome, and `I`, `FAIL` and `PATTERN` in MATCHR^%webrsp.
- Not reported: KILL, and variables passed by reference to other routines.

## Tools

- `cargo run -p m-parse --example mparse -- FILE` lists the errors; `--tree FILE` prints the tree, `--x TEXT` that of commands.
- `tests/tools/`: `ydb_compile.py` (YottaDB over a folder), `compare.py`, `lines.py` (answers for `tests/data/lines.txt`), `fuzz.py`, `scan_words.py`.
