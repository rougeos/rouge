---
id: T1531
title: Checks: reading a program's threads stops when one of them has just ended
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T07:40Z
---

## Goal

Several checks list a program's threads and then open each one's file under /proc. A thread that ends between the two makes the file go away, and the whole check file stops there: the checks after it are not run.

Seen once: run 51743153963, behaviour-3 on x86_64, `several_windows.py` line 930, after `several.ours.material.none`. The product did nothing wrong.

The same reading, without a guard, is in `kit/system/tests/storage.py`, `units.py`, `apps.py` (two places) and `artwork.py`. The other checks that read threads already leave out one that is gone.

A related weak place, from T1525's agent: `several.ours.two` in `several_surfaces.py` sleeps 0.3 s before it takes its picture, where its neighbors wait for what they read.

## Done when

- [ ] A thread that ends between the list and the reading is left out, in each of the five files
- [x] The fault is shown first: a program whose threads come and go stops the old reading, and not the new one
- [ ] several.ours.two waits for what it reads, with a bound, and no longer for a fixed time
- [ ] A whole framework run on both processor types is green with it

## Log

- 2026-12-25T07:40Z started
- 2026-12-25T07:40Z Written by the coordinator: one reader of a program's threads, kit/tests/lib/threads.py, in place of ten readings in ten check files. A thread that has ended is left out; any other error still stops the check, or a check that counts wakeups would count none and pass.
  - Tried on a Linux build machine against a program whose threads come and go, four seconds each:
  - The old reading of names stopped 341 times, and the old reading of counts 2,286 times. The new ones never did.
  - 161 of the 2,286 came as a thread ended between the opening and the reading. The checks that were thought to be guarded did not catch that kind.
  - Another user's program is refused with an error, as before.
  - several.ours.two and its neighbors now wait for their picture, 5 s at most, instead of 0.3 s.
- 2026-12-25T07:40Z checked: The fault is shown first: a program whose threads come and go stops the old reading, and not the new one
