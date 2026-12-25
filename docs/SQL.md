# SELECT on VistA, without describing a single table

VistA, the hospital system of the US Department of Veterans Affairs, keeps its data in MUMPS globals: big sorted trees, where a patient is a
line like `^DPT(1042,0)="NAME^SEX^DATE^..."`. Nothing in that line says what the third piece is. This tool lets you ask in SQL:

```
m --db FOLDER --sql "SELECT name, sex_text FROM patient WHERE date_of_birth < 2500101 ORDER BY name LIMIT 10"
```

## How a query becomes global reads

VistA's file manager, FileMan, keeps a description of every file and field, in globals as well. For each query the tool reads it anew:

1. `^DIC(2,0)` says that file 2 is called PATIENT, and `^DIC(2,0,"GL")` that its records are in `^DPT(`.
2. `^DD(2,.02,0)` says that field .02 is called SEX, that it holds codes, `M:MALE;F:FEMALE`, and that it is the second piece of node 0.
3. So `sex` is piece 2 of `^DPT(ien,0)`, and `sex_text` is what the code stands for. `WHERE ien = 1042` reads that one record; everything
   else walks through the file.

A query is one read-only transaction. If somebody changes what it has read, it starts again, so the answer is the database as it was at one
moment.

## The hard problem: what a value means

What is stored is not what people see. A date is `2650412`, and a pointer is the number of a record in another file, whose name can be a
pointer again. FileMan has rules for all of that, with odd corners: a pointer to a record that is gone shows nothing, one file is
an exception, and the format of dates is itself M code in the database. For some fields only M code makes the value readable. The tool follows
FileMan's rules exactly and refuses what needs M code. A wrong value would be worse than an error.

## How it was tested

FileMan was the judge, running on YottaDB, an established engine, with the same data. So neither our engine nor our reading of the
dictionary marked its own work. The public copy of VistA that was used has no patients: what was read are its 1,442 files with records,
such as drugs, codes, users' menus and parameters.

| Test | Result |
|---|---|
| Dictionary of VistA: files | 2,811 of 2,836 are tables; the other 25 have no fields or no name |
| Its 40,301 ordinary fields | the stored value of 40,300 can be read; the last one has no place in the dictionary |
| Fields that FileMan shows in another form | 18,772 of 21,996; the other 3,224 need M code and are refused |
| Random reads of a field, against FileMan's `GETS^DIQ` | 10,000 of 10,000 stored values and 9,936 of 9,936 readable ones the same; 64 of 64 that need M code refused |
| Random queries, against a separate checker that filters and sorts what `GETS^DIQ` gave | 1,000 of 1,000 the same, on 125 files, 601 of them with rows in the answer |
| All 19.5 million nodes before and after those queries | the same checksum, and no query called a writing function |

An earlier run of the queries matched 988 of 1,000. The other 12 were the test's fault: columns called `limit`, `from` and `group` need double
quotes in SQL. The checker was also broken on purpose in three ways, and noticed each time.

## What it cannot do

- One table per query: no joins, `GROUP BY`, `OR`, `LIKE` or functions except `COUNT(*)`. Such a query gets an error that names the
  missing part.
- No tables inside records (2,885), no texts of several lines (1,004), no computed fields (842).
- No indexes: every query without `ien = n` walks through the whole file. The largest one, with 819,701 records, took 10 seconds on a busy
  PC.
- It never writes.
- Dates are compared as they are stored, so 1965-04-12 is `2650412`.

## Not the first

Projects that did this before: FileMan's own SQLI describes its files for SQL tools, YottaDB's
[YDBOctoVistA](https://gitlab.com/YottaDB/DBMS/YDBOctoVistA) makes table definitions for the Octo database from it, and
[ferrumps](https://ferrumps.github.io/) has announced `musql`, SQL over globals for its M engine in Rust, which gave the idea for this. What is
different here is only that there is no step in between: no definitions are generated or loaded, and none can be out of date.

Test data only. This is a prototype and not for clinical use.
