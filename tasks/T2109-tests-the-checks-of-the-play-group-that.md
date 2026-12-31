---
id: T2109
title: Tests: the checks of the play group that fail now and then
status: done
owner: t-play-checks
area: os
created: 2026-12-27
updated: 2026-12-27T18:37Z
parent: T2098
---

## Goal

The integrity group `play` was red in 19 of 71 runs in three days. Some were real faults of a branch. Five of six groups that were simply run again passed, so for those the code was not the cause (T2098).

Each red of G7 and G22 since 26 December is read. A check that depends on the machine's speed is repaired so that it waits for the thing itself. A limit is not widened without a measurement. A red that shows a real race in the system is a fault of the system and gets its own task.

## Done when

- [x] Every red of G7 and G22 since 2026-12-26 is explained in the log: the branch, the system or the test
- [x] The unsteady checks are repaired, each shown red with the fault forced and green without
- [x] Ten runs of the group in a row on one image without a red that is not explained

## Log

- 2026-12-27T15:17Z started
- 2026-12-27T16:04Z Every red of G7 and G22 since 26 December is read: none was a limit too short for the machine.
  - The checks' own faults were on the branches that brought them, repaired before landing.
  - The rest were faults of the system or of a branch; Tasks ending at its start is still open (T1887).
  - One weakness left in main, repaired on base/play-checks: G7 counted a window as open before it had a picture. Shown red with the app held before its picture, green with the repair.
  - Next: take the twelfth joint branch over once it is on main, then ten runs of the group.
- 2026-12-27T16:29Z The twelfth joint branch is on main and merged in. Ten runs of the group (integrity by hand, one finished image) have started, three at a time; about 80 minutes.
- 2026-12-27T17:52Z blocked: Built and accepted; waits for the thirteenth joint branch (run 52138384319) to land.
- 2026-12-27T18:09Z The reds of G7 and G22 since 26 December, run by run.
  - Test, repaired on its branch before landing: 51981831567 (G22, the new check), 52039673601 (G7, second sign-in), 52073866289 (G7, emoji).
  - System: 51947674118 and 52030909826 (Tasks ended at its start; T1887, still open), 52061671260, 52065181218 and 52079942497 (G22, locks not in effect, repaired), 52068856132 and 52068877389 (the power service ended, repaired).
  - Both: 52047717443 (Tasks again, and the branch's new cores check).
- 2026-12-27T18:09Z Ten runs of the group on the image of run 52128091572, three at a time: 10 of 10 green, each with G7, G20 and G22 passed (52137730657 to 52147064581). base/play-checks is ready for the next joint branch.
- 2026-12-27T18:09Z checked: Every red of G7 and G22 since 2026-12-26 is explained in the log: the branch, the system or the test
- 2026-12-27T18:09Z checked: The unsteady checks are repaired, each shown red with the fault forced and green without
- 2026-12-27T18:09Z checked: Ten runs of the group in a row on one image without a red that is not explained
- 2026-12-27T18:16Z Read and accepted. All three items hold: the reds are sorted by cause, the one repair makes the check stricter, ten of ten runs are green. It lands with the thirteenth joint branch.
- 2026-12-27T18:37Z done

## Result

Lands with the thirteenth joint branch. Its full run, 52138384319, is green: 63 jobs, 407 tests, 402 passed and 5 that only record.
