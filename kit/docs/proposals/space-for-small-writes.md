# Room for a small write on a full disk (T2781)

**Decided on 2026-12-30: [D486](../../../decisions/D486-room-for-a-small-write.md).** The owner on T496 (2026-12-30): "In general, I think all app local DBs should reserve space to allow small writes, like we did for windows, that way we don't have to overdesign for the case where a write truly fails."

## The way chosen

`LiveDb.open` keeps **1 MiB for each app** in a file of its own, `spare`, in the app's `reserved` folder (no history, no backup). The database stays in `data/`, backed up as now. A write that is told the disk is full removes the file and is made once more. The log is written into the database early (every 64 pages), so that it stays short. It is about 90 lines in `live-query`. An app writes nothing for it.

It is not what the windows' database does, because that cannot work in `data/`. The disk there never writes over old data in place: every change goes to new room, so room taken in advance is not room for the next change.

**It helps once the disk has stopped filling** (a download or a copy that failed). **It does not help against a program that goes on writing**: what is freed goes to whoever asks first.

## Measured

A 512 MiB btrfs volume mounted as a person's folder is, filled to the last byte. A note's body rewritten 300 times, a sentence longer each time, each edit on the disk before the next. 200 other notes beside it. Edits saved, for notes of 2 / 20 / 200 KB:

| Way | Disk full | A snapshot just taken | A snapshot every 30 edits | Another program still writing |
| --- | --- | --- | --- | --- |
| As today | 0 | 0 | 0 | 0 |
| **Recommended** | 300 / 300 / 300 | 300 / 300 / 300 | 127 / 118 / 80 | 4 / 4 / 4 |

A new start on the full disk, after a snapshot, saved 300 of 300 at all three sizes.

The other ways, with the 2 KB note:

| Way | Disk full | A snapshot just taken | Why not |
| --- | --- | --- | --- |
| The windows' way (pages and log prepared) in `data/` | 0 | 0 | every write needs new room |
| The same, the folder not copied on write | 300 | 0 | history takes the room back every 15 minutes; `data/` would lose checksums |
| The 1 MiB file in `data/` | 300 | 0 | a snapshot holds the removed file, so nothing is freed |
| 1 MiB, SQLite's own long log | 130 | 127 | the log grows into the room |
| Same, but the log made short only when the room is given up (200 KB note) | 300 | 88 | the long log is already in the snapshot |
| 4 MiB | 300 | 300 (300 with a snapshot every 30) | four times the space; 6 edits against a writer |

- An edit at the note's start, which writes every page again, gave about the same figures as one at its end (file of 1 and 4 MiB, 20 and 200 KB).
- One immediate second try is enough; waiting 100 ms and trying a third time never helped.
- Every case read back in a new process as many edits as were acknowledged, and passed `integrity_check`.

Against the other ways tried before: a small database of its own in `reserved/` (`openState`) takes every small write, also against a writer (T1632, T2063). It is the only promise, and it is not backed up.

## Costs

| | |
| --- | --- |
| Disk, each app with a database in `data/` | 1 MiB (50 apps: 50 MiB) |
| Each backup and each snapshot | nothing: `reserved/` is in neither |
| First open | about 6 ms more (7.7 against 1.6 ms); 4 MiB: 20 ms. Later opens: nothing |
| A write with room | mean 0.06 → 0.10 ms (2 KB note), 0.15 → 0.23 ms (200 KB); one in a hundred takes 2 to 2.5 ms, where the log is written into the file |
| After a snapshot | the next edits take up to 0.5 MiB of new room (2 KB note), 0.9 MiB (200 KB); with the long log 2.6 to 2.8 MiB |

## What happens when more must fit

- The write fails as today (`isDiskFull`). The app keeps the draft and says that the disk is full. A larger write than the room (an import, a pasted picture) fails at once.
- The room is given up once. It is made again at the next open, or a minute or more later after a write that worked, and only with 16 MiB free.
- It is no second copy of the draft: an app closed while the disk stays full loses what was not saved (D543).

## What an app's author would notice

- Nothing to call. Only databases in the app's `data` get it; a cache or a database in memory does not.
- On a full disk, the function given to `transaction` may run twice: the first time is undone whole. It should change nothing but the database.
- Two edits of one row still meet as before: room does not settle them.

## What the system has to give

Nothing new: the folder is there (T2062), and no quota is needed. To tell OS: `reserved/` gets a second file of the framework's. The account's folder is full only once the computer's disk is down to the system's reserve (spec 26), and a larger folder or a ballast of the system's would be taken by a writing program just the same (T1632: 121 of 1,000). Where history is thinned on a full disk, the room lasts longer.

## Not tried

Our own kernel and image; x86_64; an account's encrypted folder; a Mac (no `reserved/`, so nothing changes); real snapshots every 15 minutes (the trial took one every 30 edits); a note of more than 200 KB; several apps giving their room up at once; `openState`'s own full-disk trial with this change in.

The trial: `kit/packages/live-query/trial/small-writes.mjs` (`small-writes.sh` on a hosted runner; kernel 7.0.0, arm64, Node 26.15.1, SQLite 3.54.1). Runs gh-52739568528, gh-52740240467, gh-52740843511 and gh-52742186853.
