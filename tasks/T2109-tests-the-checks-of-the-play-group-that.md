---
id: T2109
title: Tests: the checks of the play group that fail now and then
status: in-progress
owner: t-play-checks
area: os
created: 2026-12-27
updated: 2026-12-27T16:29Z
parent: T2098
---

## Goal

The integrity group `play` was red in 19 of 71 runs in three days. Some were real faults of a branch. Five of six groups that were simply run again passed, so for those the code was not the cause (T2098).

Each red of G7 and G22 since 26 December is read. A check that depends on the machine's speed is repaired so that it waits for the thing itself. A limit is not widened without a measurement. A red that shows a real race in the system is a fault of the system and gets its own task.

## Done when

- [ ] Every red of G7 and G22 since 2026-12-26 is explained in the log: the branch, the system or the test
- [ ] The unsteady checks are repaired, each shown red with the fault forced and green without
- [ ] Ten runs of the group in a row on one image without a red that is not explained

## Log

- 2026-12-27T15:17Z started
- 2026-12-27T16:04Z Every red of G7 and G22 since 26 December is read: none was a limit too short for the machine.
  - The checks' own faults were on the branches that brought them, repaired before landing.
  - The rest were faults of the system or of a branch; Tasks ending at its start is still open (T1887).
  - One weakness left in main, repaired on base/play-checks: G7 counted a window as open before it had a picture. Shown red with the app held before its picture, green with the repair.
  - Next: take the twelfth joint branch over once it is on main, then ten runs of the group.
- 2026-12-27T16:29Z The twelfth joint branch is on main and merged in. Ten runs of the group (integrity by hand, one finished image) have started, three at a time; about 80 minutes.
