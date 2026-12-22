---
id: T452
title: Account storage: what resizing costs on an aged folder, and whether a limit by quota could replace it
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T09:10Z
---

## Goal

The owner asked (2026-12-21) why a folder's size is changed by moving files, and whether the size could be a plain number instead, with the folder's disk left virtual.

Two things to measure before anyone argues from paper, since spec 31 turned the quota design down (option 4c) on recalled facts, not on an experiment:

1. What the built design costs on a folder that has been used for a long time: age a folder (months of writes and deletes, replayed), then measure what the shrink at sign-out moves and how short of its target it stops, and what a second person's sign-in costs the first.

2. Whether a limit by quota could give the same promise (disk full at the write, nothing accepted and then lost) with no moving: btrfs simple quotas inside the folder, discard on, the folder's disk left sparse. To find out: how far the folder's own bookkeeping can overshoot its limit, whether the space punched out of the middle of the image really returns on the partition (spec 31's E6 and E7 measured a leak there), and what snapshots every 15 minutes cost with simple quotas on.

The result is a recommendation to the owner; nothing in the account service changes before that. It waits behind the bricks: the built design loses nothing and its measured cost is small.

## Done when

- [ ] Both measurements are made in a VM and on the lab PC's disk, with their numbers in spec 31
- [ ] The owner has a recommendation: keep the resizing, or move to a limit by number, with what each costs

## Log

- 2026-12-22T08:00Z Coordinator: a third point for this task, from the owner's next question (2026-12-21: 'why do we need the every 5s process? Shouldn't it be needed only at sign-in sign-out?').
  - The loop exists for what changes between sign-ins: two people signed in and one filling up, the system eating into the reserve or freeing space, and a folder left smaller by a close that failed.
  - With one person signed in and no update running it finds nothing, and wakes the processor every 5 s for that.
  - To weigh here: run the rebalance only at sign-in, sign-out, account creation and an update's request (which already call it), plus a low-space signal from a folder or the partition in place of the timer. Measure the wake-ups saved on a laptop and say what the signal would be
- 2026-12-22T08:01Z started
- 2026-12-22T08:02Z Coordinator: started at the owner's word (2026-12-21: 'Let's wait to see what the research shows then'), with a research agent on the build machine. Three experiments continuing spec 31's series: E9 (the built design on an aged folder: what a shrink moves and how far it gets in its 10 s), E10 (a limit by simple quota on a sparse image: is the error at the write, how far real use overshoots, whether an accepted write can still be lost, whether freed space returns, what snapshots cost), E11 (what the 5-second loop does and what events could replace the timer). Nothing in the account service changes in this task. T050's question goes back to the owner's inbox with the numbers
- 2026-12-22T08:03Z Research agent: started. Plan: E9 (shrink cost, aged against young folders), E10 (simple quotas in place of resizing), E11 (what the 5 s loop does, and what could wake it instead), on the OrbStack build machine, kernel 7.2.12, btrfs-progs 7.1 (simple quotas are supported there). Results as new scripts in the disk-full experiments.
- 2026-12-22T08:11Z E9 smoke runs work (12 GiB partition, folder grown to 10.2 GiB). First look, aged at 50 %: the sign-out ladder climbs from used + 128 MiB to 2 GiB above it, and one no-budget sign-out kept the whole 10 GiB (every rung refused). Running the full matrix now: young and aged, 20/50/80 %, 5 runs each.
- 2026-12-22T08:27Z E9 measured (build machine, kernel 7.2.12; 12 GiB partition, folder grown to 10.2 GiB; 5 runs a kind).
  - Young folders shrink to their target at sign-out in 0.02 to 3 s, moving at most 1.6 GiB.
  - Aged folders (55 to 63 GiB written; ageing plateaus after 2 to 3 sessions) close at about 2 GiB above the target at 20 % use, 2 to 4.5 GiB above or not at all at 50 %, and never at 80 %: 0 of 20 shrinks there gave anything back, a second person's sign-in included.
  - A sign-out moved up to 12 GiB inside the folder for that, and hit the 10 s budget twice.
  - The cause is chunk packing (1 GiB data chunks left partly used), not the budget. E10 parts a and b ran; c, d and e next.
- 2026-12-22T08:38Z E10 so far (build machine, kernel 7.2.12, btrfs-progs 7.1; simple quotas made by mkfs, since this machine refuses the quota ioctl).
  - (a) every write mode gets 'No space left on device' (ENOSPC, not EDQUOT) at the write at the limit, mmap a SIGBUS; nothing accepted was lost.
  - (b) the image can exceed the limit by 124 % (tiny files with xattrs: metadata counted once, stored twice); snapshots 7.6 %; large files 1 %.
  - (c) E1's failure (critical space allocation error, read-only, a write accepted then gone) with margins of 0, 256 MiB and 1 GiB; one run with 3 GiB of margin (150 % of the limit) survived.
  - (d) 30 cycles of write, delete, trim leaked 2 GiB on the partition, about 68 MiB a cycle, still growing.
  - Remaining: d with async discard, e (cost), c with discard=sync and single metadata.
- 2026-12-22T08:54Z E10 (c) repeated and varied.
  - discard=async, 1 GiB of margin, a second run: read-only again, and a 64 MiB write accepted by write() was gone after the remount (E1's loss).
  - discard=sync (the folder discards at each commit): no failure with 1 GiB or 256 MiB of margin, single or DUP metadata, the partition's metadata full too; the image stayed within 7 to 86 MiB of the quota's count.
  - Next: sustained churn at the limit with discard=sync, the leak with discard=sync and with the image's loop in direct I/O, the cost of discard=sync, then E11 alone (an earlier E11 run was spoilt by the other experiments' sync calls, which commit every btrfs on the machine).
- 2026-12-22T09:10Z E9, what of the size kept is btrfs's own: after each unlimited shrink, the smallest size btrfs takes was found by bisection (3 runs at each use).
  - At 20 % and 50 % used, btrfs refuses about 1.5 GiB above the target (used + 128 MiB); the ladder of the service stops about 0.5 GiB above that.
  - At 80 % used, btrfs takes nothing below the full size.
  - With 256 MiB data chunks instead of 1 GiB: the same 2 GiB kept above the target at 50 %, a little more shrink at 80 %.
  - Now measuring what a balance of the chunks used under 75 % costs before the shrink, and what it buys.
