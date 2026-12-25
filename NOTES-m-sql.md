# m-sql notes

`m_sql::query(store, job, sql)` answers one query, `tabs` prints it. The one-page summary is docs/SQL.md.
Everything goes through `trait Store`; the interpreter is not involved.

## Decisions

- **No SQL parser crate.** The part of SQL that is here is small (`parse.rs`, 200 lines), and our own parser can say about each
  missing part that it is missing.
- **Names.** Lower case, other characters as one underscore, one in front of a digit: `1010EZ HOLDING` is `_1010ez_holding`. If several
  files or fields of a file have the same name, all of them get their number behind it, and the bare name is an error that lists them.
  A readable form is `<column>_text`.
- **NULL is the empty string**, as in FileMan. It comes last in `ORDER BY`, first with `DESC`, as in PostgreSQL, and no comparison holds.
- **Numbers, dates and pointers compare as numbers.** What is stored there but is no number comes after all numbers and is only `<>`.
  All else compares by byte.
- **Equal rows** stay in the order of their record numbers.
- **`*`** leaves the `_text` columns out: where M code is needed there is none, and no `*` would work on such a file.
- **Refused by the dictionary, not by the data:** if a field can need M code, its `_text` is an error even where the stored value
  happens to need none. Only pointers to one of several files are decided by value.
- **Dates.** `^DD("DD")` holds M code for them. `S Y=$$FMTE^DILIBF(Y,"5U")` and the formats 1, 1U and 5 are known; another one is refused.
  FileMan 22.2 with patch 10 ignores that node and always uses 1U. The data do not show which FileMan it is, so there the readable
  form can be `JAN 1,2016` where FileMan says `JAN 01, 2016`.
- **Output:** one line per row, tabs between values; tab, line feed, return and backslash in a value are `\t`, `\n`, `\r`, `\\`.

## Known limits

- Text in a query is UTF-8, and what is stored is compared byte by byte. Letters outside ASCII are found only if they are stored so.
- `--stop` waits for a running query for up to ten seconds, then cuts it off. It only reads, so nothing is lost.
- FileMan does not show records that have a node -9. There is none in VistA; we would show it.
- The whole answer is in memory before the first row is printed, because a conflict can restart the query.

## Tests

- `cargo test -p m-sql`: a small dictionary made in the test. `cargo test -p m-cli --test sql`: the program, alone and beside a server.
- `python harness/sql.py fields SEED COUNT` and `queries SEED COUNT [--sum]`: against FileMan on YottaDB, with all of VistA.
