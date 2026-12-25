# m-store notes

**Usable (2026-12-24): `m_store::MemStore::new()`, `m_store::DiskStore::open(folder)`, `m_store::Locks::default()`.**
Signatures are as first given. One addition to the trait: `t_restart`.

## For the interpreter

- `StoreErr::Restart` can come from any data call inside a transaction, also from `set` and from a nested `t_start`. The
  transaction is gone then: unwind to the outermost TSTART and call `t_start` again. Until you do, each data call returns
  `Restart`. The store counts the tries; the fourth runs with other writers held off.
- For the TRESTART command call `t_restart(job)`, then `t_start`.
- `StoreErr::Io` from `t_commit`: nothing was committed, and the transaction is still open. Roll it back or try again.
- `update`'s callback must not call the store.
- The store has no limits on key or value length. YottaDB's errors for those are yours.

LOCK, as YottaDB answered (`crates/m-store/tests/data/locks.txt`):

| Case | YottaDB |
|---|---|
| `LOCK x` without a plus | releases everything first, and it stays released if the new lock times out. A job waiting for `x` gets it before the owner gets it back (20 of 20) |
| Same name twice in a list | `LOCK (x,x)` counts 1, `LOCK +(x,x)` counts 2, `LOCK -(x,x)` takes off 2 |
| `LOCK -x`, not held | nothing happens, `$TEST` unchanged |
| `LOCK -x:0` | sets `$TEST` to 1 |
| Negative timeout | **waits**, it is not zero. Pass `None` |
| Release inside a transaction of a lock held before TSTART | error TPLOCK, lock kept |
| TROLLBACK, also to a level, and restart | release the locks taken since then |
| Count above 511 | error LOCKINCR2HIGH |
| Waiters | first come, first served. A job waiting for a list holds no part of it |
| Deadlock without timeouts | not detected; the same here |
| `ZSHOW "L"` | last touched first; `Locks::list` has that order |

TROLLBACK to the current level is error INVROLLBKLVL; the store ignores it.

## How it works

`engine.rs` runs transactions over any ordered tree, optimistically. A transaction notes each key range it has read, gaps
included. A commit that really changes something in such a range marks that transaction as lost at once, so it never sees a
mixed state. Commit order is a serial order.

On the fourth try other writers wait. That ends if the transaction makes no store call for 0.5 s (doubled for each further
try), because it may be waiting for a LOCK held by one of those writers. So `$TRESTART` can pass 3 here in that one case.

`disk.rs`: a commit goes to a log and to an overlay in memory. At 32 MB a thread moves the overlay into a redb file in one
synced redb transaction, then deletes the log.

## Why this design

`examples/design.rs`, 300,000 nodes, second of two runs, one job:

| | redb alone, not synced | redb alone, synced | own tree and log |
|---|---|---|---|
| Sets per second | 55,632 | 250 | 215,608 (1,647 synced) |
| Survives a process kill | no, recent commits are lost | yes | yes |
| Gets per second | 965,772 | same | 1,193,102 |
| Next key per second | 1,213,860 | same | 2,346,630 |

Our own tree would have to hold all data in memory and read it all at each start. So: our log and overlay in front, redb
behind them.

## Speed

One job, 300,000 nodes, thousands per second, on a busy PC: expect a factor of two either way. Ours: two runs of
`examples/speed.rs`, Windows, called from Rust. YottaDB: five runs on disk (four for the transaction), in WSL, called from M, no journaling. So this gives
the order of magnitude, not a ranking.

| | Memory | Disk | YottaDB |
|---|---|---|---|
| Set, new node | 976-1,128 | 237-245 | 376-879 |
| Set, existing node, random | 514-557 | 220-221 | 155-354 |
| Get, random | 692-783 | 841-1,047 | 169-429 |
| `$ORDER`, random | 370-503 | 295-372 | 174-441 |
| `$ORDER`, in sequence | 646-803 | 485-513 | 2,112-4,869 |
| Transaction of 2 gets, 5 sets | 128-158 | 100-101 | 198-465 |

With 8 jobs on disk: 3.8-5.8 million gets per second in total, 166,000-171,000 sets, 65,000-79,000 transactions.

## Keys read ahead

`$ORDER` and `$QUERY` ask for one key per call, and a search in the file costs as much as reading four keys in a row. So `ahead.rs` reads the next
keys along: 4 from the second step of a walk on, then 8, up to 64. Each thread remembers four walks, for loops in loops.

- **Only from the database file.** A snapshot of it never changes; the next move makes another one with another number, and that number is
  the only thing to check. What is newer (`mem`, `old`, the levels of a transaction) is looked at in every step as before. So a SET, KILL,
  commit or rollback, by this job or another, cannot make a key wrong, and nothing has to be told of them.
- **Transactions** note what the program was given, not what was read ahead. No restart comes from it.
- **Large subtrees** are not walked through. If less than about a quarter of the keys was of use, the next steps search again, and the
  next try comes after 4, 16, then 64 steps.
- Not done: the same for `mem`. Its keys change with every commit, which would need the invalidation rules that this design avoids. Two smaller
  changes helped there: `order` makes two temporary keys instead of five, and the map is searched for one end of the range, not both.

Microseconds per step in M, 200,000 nodes, best of several runs in turn on a busy PC, before and after (2026-12-24):

| | Before | After |
|---|---|---|
| `$ORDER`, nodes in the file | 1.26 | 0.61 |
| the same, and each value read | 1.87 | 1.17 |
| `$ORDER`, nodes still in memory | 1.28 | 0.70 |
| the same, and each value read | 1.81 | 1.15 |
| Backwards, in the file | 1.29 | 0.69 |
| A loop in a loop | 1.83 | 0.91 |
| `$ORDER` and a SET of another global | 4.78 | 4.11 |
| `$ORDER` in a transaction | 2.96 | 2.39 |
| Single `$ORDER`, random, in the file | 2.86 | 2.88 |
| Single `$ORDER`, random, in memory | 1.73 | 0.95 |
| SET | 3.43 | 3.49, and 3.42 for a second copy of the old program: noise |

`tests/ahead.rs` changes the global during the walk: nodes killed or added at each place that matters, by the same job and another one, inside
nested transactions, while the file is replaced, and at random. The random tests in `tests/model.rs` have walks too.
Each rule in `ahead.rs`, and the ones around it, was then broken in a copy of the code, 16 faults, one at a time: the tests noticed all of them, some by
never ending.

`many_at_once` does it with 13 threads for five seconds: six walk past nodes that others write beside and below, three go through a queue that is filled
behind and emptied in front, and counters say which key must come. About 5 million steps while the file is replaced 100 to 250 times. With one `id` for
all states of the file it fails at once.


## What is promised, and tested

Tested: **process kill** (TerminateProcess). Every reported commit is there and every transaction is whole.
By design but **not tested**: after a power cut the store is as it was after some earlier commit, normally about a second back;
with `Options::sync`, after the last one.

| Test | Size |
|---|---|
| Kill rounds | 1,000 of 1,000 good, 256,246 reported transactions; again with keys read ahead: 1,000 of 1,000, 97,372 transactions; 150 more with the moment between two commits stretched (`KILL_PAUSE`) |
| Killed while a new database is made | 600 of 600 can be opened afterwards |
| Log cut at every byte, each byte damaged, gap between logs | all give the state after a whole commit |
| Random operations of one job against a plain model | 1,000,000 on each store |
| Six jobs, replayed in commit order against the model, lost attempts included | 599,469 in the largest run, half of them on each store, with 21,332 restarts |
| Random operations with nested transactions, answers from YottaDB | 20,000 of 20,000 on each store |
| Conflict cases asked of YottaDB (`tests/data/tx.txt`) | 15 asked; `basic.rs` tests the same kinds of case |

Two things the first 1,000 rounds did not show, found by a second set (2026-12-24):
- A process killed while it made a new database left a `base.redb` that could never be opened. It is now made as `base.new`
  and renamed.
- The test's own rule for the single SET was wrong: two kills in a row can each skip one. The rule is exact now.

If `base.redb` is missing and the logs do not begin with the first commit, opening is an error and the logs stay. Before, they
were deleted.

23 faults were put into a copy of the code on purpose, one at a time. 22 were noticed (two of them because the tests hung).
The other one, moving the overlay in two redb transactions, does no harm in a process kill, only in a power cut. This was done
before the last changes to the engine (the 0.5 s became idle time instead of total time; `len_one` for `order`).

Larger runs: `MODEL_OPS=250000 cargo test -p m-store --test model`,
`KILL_ROUNDS=250 KILL_FROM=1 cargo test -p m-store --test kill -- --nocapture`.

## Known gaps

- Power cuts, and a disk that fills up while the overlay moves to the file, are not tested. A log that cannot be written is.
- YottaDB also restarts for changes near what was read (same block), and when two jobs only set the same node. We do not, so
  `$TRESTART` can be lower here.
- Writers take turns at the log, one system call for each commit, so sets do not get faster with more jobs. With
  `Options::sync` each commit syncs by itself; commits of several jobs are not combined.
- `$ORDER` in sequence is still slower than YottaDB's, see "Keys read ahead". The table under "Speed" is from before that change.
- One process at a time can open a database; a second one gets an error.
- The database file does not shrink after large kills.
- An open transaction is held in memory. One commit can be at most 4 GB.
