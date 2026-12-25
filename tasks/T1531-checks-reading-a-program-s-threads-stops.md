---
id: T1531
title: Checks: reading a program's threads stops when one of them has just ended
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T08:23Z
---

## Goal

Several checks list a program's threads and then open each one's file under /proc. A thread that ends between the two makes the file go away, and the whole check file stops there: the checks after it are not run.

Seen once: run 51743153963, behaviour-3 on x86_64, `several_windows.py` line 930, after `several.ours.material.none`. The product did nothing wrong.

The same reading, without a guard, is in `kit/system/tests/storage.py`, `units.py`, `apps.py` (two places) and `artwork.py`. The other checks that read threads already leave out one that is gone.

A related weak place, from T1525's agent: `several.ours.two` in `several_surfaces.py` sleeps 0.3 s before it takes its picture, where its neighbors wait for what they read.

## Done when

- [x] A thread that ends between the list and the reading is left out, in each of the ten check files that read them
- [x] The fault is shown first: a program whose threads come and go stops the old reading, and not the new one
- [x] several.ours.two waits for what it reads, with a bound, and no longer for a fixed time
- [x] A whole framework run on both processor types is green with it

## Log

- 2026-12-25T07:40Z started
- 2026-12-25T07:40Z Written by the coordinator: one reader of a program's threads, kit/tests/lib/threads.py, in place of ten readings in ten check files. A thread that has ended is left out; any other error still stops the check, or a check that counts wakeups would count none and pass.
  - Tried on a Linux build machine against a program whose threads come and go, four seconds each:
  - The old reading of names stopped 341 times, and the old reading of counts 2,286 times. The new ones never did.
  - 161 of the 2,286 came as a thread ended between the opening and the reading. The checks that were thought to be guarded did not catch that kind.
  - Another user's program is refused with an error, as before.
  - several.ours.two and its neighbors now wait for their picture, 5 s at most, instead of 0.3 s.
- 2026-12-25T07:40Z checked: The fault is shown first: a program whose threads come and go stops the old reading, and not the new one
- 2026-12-25T08:03Z reworded item 1 of 'Done when'; it was: A thread that ends between the list and the reading is left out, in each of the five files
- 2026-12-25T08:03Z checked: A thread that ends between the list and the reading is left out, in each of the ten check files that read them
- 2026-12-25T08:03Z checked: several.ours.two waits for what it reads, with a bound, and no longer for a fixed time
- 2026-12-25T08:03Z Read before landing: every other check that reads a program's threads already leaves out one that has ended (kitapp.py, drawn_on.py, probe_log.py, canvas_checks.py, the portal's and the compositor's own).
  - Rebased on main, 453dbb415: its code is the tree of the run in progress, to the byte.
  - That run is green on arm64 and on macOS, with main's counts of checks. The x86_64 jobs are still to come, and nothing lands before they are read.
- 2026-12-25T08:23Z checked: A whole framework run on both processor types is green with it
- 2026-12-25T08:23Z Landed on main as 774c666a1. The whole run 51749149677 was read, every job: green on arm64, x86_64 and both macOS versions, 0 FAIL, and the same 5,687 checks by name as main's own run of the same day.
  - The plain tests ran again on the tree that landed: 0 failures in its three groups.
- 2026-12-25T08:23Z done

## Result

On main (774c666a1). A check that reads a program's threads no longer stops when one of them has just ended. The reading is in one place now, kit/tests/lib/threads.py, and ten check files use it.

The three checks of several surfaces wait for the picture they read, five seconds at most, and no longer for a fixed time.
