# Notes from the devices, the terminal and the program `m`

## Differences kept on purpose
- `R X:-1` on a terminal: YottaDB waits without limit (for -.001 and below, down to about -10**6 seconds). We take a negative time as 0, as the
  standard and the MVTS tests 12067 and 12068 want; YottaDB fails those two.
- A LISTENing socket takes connections from this computer only (127.0.0.1) unless the environment variable `M_LISTEN` gives another address, for
  example `M_LISTEN=0.0.0.0`. YottaDB listens on all addresses. `LISTEN="127.0.0.1:9000:TCP"` works here as well; YottaDB hangs on it.
- An OPEN of a file, a PIPE or a socket whose EXCEPTION returns without going somewhere else repeats the line, as in YottaDB. That can be endless
  in both.

## The right margin (asked from YottaDB in about 700 cases, `margin-*`, `zwrite-cut` and `filter-words` in tests/dev/tty)

- With FILTER the check for the margin comes before every character, an ESC too. An escape sequence moves no column.
- If an escape sequence of the same string begins in the last two columns, no line break is sent for the rest of that string; $X and $Y go on as if it had been.
- "The same string": neighbouring constants of one WRITE are joined, wherever they stand (`W $C(27)_"[m","abc"`, `*65` too). We join
  literals and $CHAR of numbers. YottaDB also joins other constant expressions (`1+1`, `$E("abc",1)`); we do not, which shows only within two columns of the margin.
- ZWRITE and ZSHOW cut their lines at WIDTH themselves, wherever $X is and even with NOWRAP. Only a STREAM file with NOWRAP is not cut.
- FILTER looks only at the first letters: ESC, CHAR, NOESC, NOCHAR. From the second wrong word in a row on, YottaDB starts a new line before its message; we do not.

## Several programs on one database
The first `m --db X` opens the database and is the host. Every further one connects to it and is only a terminal: the host runs its job
as one more thread of its engine. So globals, locks, transactions and $ZSIGPROC work between programs as between jobs begun with JOB.
`m --db X --server` is a host without a program of its own, `m --db X --stop` ends whoever has the database open. The code is in
`crates/m-cli/src/share/` (host.rs, client.rs, wire.rs for the protocol, secret.rs for the address file); what belongs to one program
is in `crates/m-run/src/session.rs`, and where a job's input and output go in `dev/home.rs`.

- **Who is the host**: whoever holds the lock on `m.lock` in the database's folder, from before it opens the database until after it has
  closed it. The system gives the lock back however a process ends, so a file `m.server` found by the next holder is old and is removed.
  A program tries both, lock and connection, in turns for 30 seconds.
- **Connection**: TCP on 127.0.0.1. `m.server` holds the port and two random keys of 128 bits: one the caller has to send, one the host
  answers with before the caller tells it anything. A wrong key is hung up on without a word, another protocol version gets a reason.
  The file has mode 0600 on Unix; on Windows the folder's rights decide who can read it. **Whoever can read it can run commands as the
  host's user** (OPEN of a PIPE is enough), so a database folder must not be readable for people who may not do that.
- **What stays with the client**: the console and its raw mode, ZSYSTEM. PIPE children, files and sockets are opened by the host's process,
  with the client's folder and environment. $JOB is the client's process number.
- **The end of a client**: its job ends before its next line, or at once where it waits. No trap runs, locks are free, an open transaction is
  rolled back, jobs it began with JOB go on. That is what YottaDB does when a process is killed.
- **The end of a host**: if killed, its clients end with a message and code 2, and the next program opens the database. An ordinary host
  whose own program is done waits for the others and for jobs.
- **--stop**: every job ends as with `mupip stop` (message FORCEDHALT, code 241, no trap, rolled back). It returns when the database is
  closed. After ten seconds the host ends with whatever is left; the log keeps what was committed. A job in ZSYSTEM, or one whose program
  does not take its output, can use up these ten seconds: it notices only afterwards.
- A socket must not be copied with `try_clone` on Windows: the copy goes to every child process, and the connection then lives as long as the
  child. SOCKET devices had that mistake as well.

Speed as a client (2026-12-24, one PC, medians of 3 to 7): computing, writing, input and transactions as in a program of its own; reading 300,000 nodes in
order takes about a third longer. A keystroke is answered 0.05 ms later. Terminals in a real Windows console (alone, as a client, and with the
window closed inside a transaction) were tried with a script that is not in the repository.

Different from YottaDB:
- A client that dies while it computes is gone at once. YottaDB's process goes on after a hang-up until it reads or writes.
- An error of standard output (a closed pipe, a full disk) reaches the program one write later than it happened.
- All jobs run as the host's user, with its rights, time zone and priority. Ctrl-C or a closed window at a `--server` ends all.
- $ZSIGPROC: 3 and 15 stop the job with the message for 15, 9 ends it silently, other signals do nothing. In YottaDB 3 has a message of its own.
- `^$JOB` exists only with the parser's extensions, so programs cannot see it, as in YottaDB.

## Not done
- FIFO devices, LOCAL sockets (`LISTEN="a.sock:LOCAL"`), `WRITE /TLS`, `/PASS` and `/ACCEPT` (they need a LOCAL socket or a TLS library). They give
  an error, for `/PASS` not YottaDB's (LOCALSOCKREQ for NOSOCKHANDLE).
- What is written to a socket goes out with `!`, `#`, a READ, USE, `/WAIT`, CLOSE, HANG or after 4096 bytes. A program that writes without any of
  these and then computes for a long time keeps the other side waiting; YottaDB sends after its ZDELAY.
- $ZSOCKET's ZBFSIZE and ZIBFSIZE are what was asked for; the system's own buffers are not changed.
- Ctrl-S, Ctrl-Q and Ctrl-Z do nothing at a terminal. The console is not read while ZSYSTEM runs a program.
- Exit codes of processes that a signal ended ($ZCLOSE of a PIPE) are right for Git's and Cygwin's programs on Windows, otherwise what Windows says.

## Not tested
- Everything that is only for Linux: `mod sys` for Linux in console.rs, `protect` in file.rs, `to_path` in fs.rs. There was no compiler for Linux
  here, so that code has not even been compiled.
- Real Windows console: driven through a pseudo console, by a program alone and as a client, with the same result (typing, editing, recall, Ctrl-C, NOECHO, ESCAPE, TERMINATOR, UTF-8, ZSYSTEM, return to
  cmd.exe), but only looked at; there is no YottaDB to compare with and no saved test.
- Sockets between two computers.
- Several programs on Linux, and a database folder on a network drive.
- Clients with other rights than the host's.

## Tests
- `tests/share.rs`: several programs on one database. `devices.rs` does everything twice, by a program alone and by the client of a server.
- On 2026-12-24 Windows Defender put a copy of the program into quarantine (`Trojan:Win32/Bearfoos.A!ml`, a guess by machine learning) while
  the MVTS and a script with a pseudo console were running it. Nothing was changed to avoid that.
- `cargo test -p m-cli` runs the program against saved YottaDB output: 276 cases with files, pipes and sockets, 130 runs (98 of them
  sessions at the prompt without a terminal, from `prompt_cases.py`), 30 terminal sessions. What is
  known to differ, and why, is in the three `known.txt` under `crates/m-run/tests/dev/`; when something there is repaired, take its line out.
- The scripts that asked YottaDB: `files.py`, `run_cases.py`, `play.py`, each with `--save`. In terminal output nothing is removed or replaced but the
  number in `/dev/pts/N`; YottaDB's escape sequences have to match too. In the others folder names, process numbers, socket handles and
  ports are replaced by `<D>`, `<pid>`, `<n>` and `<port>`.
- Many cases depend on time (pauses of 60 ms to 300 ms). On a very busy computer some differ by chance: files, pipes and sockets are then played
  again, up to five times, and the test says which ones needed it. For a terminal session, run the test again.
