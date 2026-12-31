---
id: T2795
title: Checks: the blur's cost is compared with room for how much it varies
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:47Z
---

## Goal

The check that the blur's steps add up to about what the blur adds to a frame was red once in Build 81's last run on x86_64, and passed at the repeat with 0.61 against a lower bound of 0.60.

Seven readings that passed, on both processors, stand between 0.61 and 0.86; the red one was 0.55. The compositor's code was the same in the last three runs. The bound is too near, and the check will go red by chance again.

## Done when

- [x] The bound stands on the spread of at least ten runs on each processor, or the check compares something steadier
- [x] It is still red when a step of the blur is left out of the count

## Log

- 2026-12-30T18:52Z A second check of the same kind was red once on main's run of the 81st build, arm64, and green at the repeat with the same sources: a pass suddenly 6 ms long is too late once (T1390): 0 too late, 42 that had waited. Take both in this task.
- 2026-12-30T21:54Z started
- 2026-12-30T21:54Z Harvested about 300 blur-sum readings and the T1390 red run's log from earlier desktop runs. T1390: passes waited 10.4 ms instead of 12.5 there, so the fixed 6 ms pass still made its refresh. Now collecting readings in hosted jobs on branch kit/t2795-steady-checks.
- 2026-12-30T22:21Z Readings in hosted desktop jobs (run 52847681322): T1390 reproduced on demand (passes waiting 8.3 ms, the set 6 ms pass: 0 too late, 42 that had waited) and fixed by sizing the pass from the wait. The blur sum against what the blur adds read 0.62 to 1.13 on busy runners; against the very passes it was timed in it holds. Change pushed (cafc881efd); now proving both checks against their faults.
- 2026-12-30T22:46Z Done, at 9fffd1e99d on kit/t2795-steady-checks; the net change is desktop/compositor/test/headless-check.py alone.
  - Blur: the steps and the frame's own pass are held against the very passes they were timed in (best of five rounds, at least 0.80), and each step must have its share of the pass.
  - Late pass: its length is taken from how long passes wait.
  - Run 52851584561, both processors, quiet and busy: green every time (24 blur runs, 36 late-pass runs); red for each blur step left out of the count (32 of 32), and for a late pass that does not end the waiting (12 of 12).
  - Not run: a whole desktop run on the branch.
- 2026-12-30T22:46Z checked: The bound stands on the spread of at least ten runs on each processor, or the check compares something steadier
- 2026-12-30T22:46Z checked: It is still red when a step of the blur is left out of the count
- 2026-12-30T22:47Z Read by the coordinator at 9fffd1e99d: right, and goes into the 83rd build.
  - The blur's steps are held against the clock of the very frames they were timed in, and each step has to have its share; a step left out is red every time (32 of 32), an unbroken blur green 24 of 24, also on a busy machine.
  - The pass made to be late is now long enough to be late, however long passes were waiting. Unbroken it is green 36 of 36; with the rule taken out, red 12 of 12.
- 2026-12-31T03:47Z done

## Result

On main with the 83rd build of the desktop (6d5310e686): the blur's cost is compared steadily, and leaving a step out still turns the check red.
