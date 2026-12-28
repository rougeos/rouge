---
id: T1500
title: Tests: integrity.py is split along its groups
status: done
owner: t1500-split
area: os
created: 2026-12-24
updated: 2026-12-28T06:04Z
parent: T1389
---

## Goal

The shared harness (arguments, results, VM and disk helpers) goes to integrity_lib.py, and the tests move word for word into a file each for session, play, sleep, development door and product credentials. integrity.py keeps TESTS and main.

When: after the open branches that touch integrity.py have landed or their owners are told.

## Done when

- [x] `list(integrity.TESTS)`, the record() IDs and the check names read from the syntax tree are the same before and after.
- [x] `integrity_groups.py plan` prints the same for each half.
- [x] A hand run of integrity.yml against an earlier base run's images gives the same IDs, results and check names.

## Log

- 2026-12-27T23:13Z assigned: t1500-split
- 2026-12-27T23:16Z started
- 2026-12-27T23:16Z Work started on base/test-split: the split is made by a script that can run on any later state of the two files.
- 2026-12-27T23:23Z Split made by script on base/test-split: ten files for integrity.py's tests and harness, integrity.py keeps TESTS and main. Comparer: same TESTS, record() ids, check names, definition texts and group plans. check-sources 33 passed, 0 failed, 3 not run here. Hand runs on built images are next.
- 2026-12-27T23:24Z Repeatability: the script run twice gives the same output, and on a scratch merge of base/wifi-helper, base/leave-prepare and kit/t2213-image-lines (not pushed) the comparer says the same: 63 tests, unit tests pass.
- 2026-12-28T00:37Z Hand run integrity.yml on base/test-split, run 52193498587, against run 52185682085's images: 143 results each, same IDs, titles, criteria and check names. Red in mine: S1 and G8, red in that run too with the same failing check. MG1 and X2 passed in mine and failed there.
- 2026-12-28T01:28Z Read by the coordinator: `guest_lib.py` and the guard (a6d4878e8), and the comparisons. Accepted.
  - The guard refuses unless the machine is virtual and runs the TEST image.
  - The script runs last on the sixteenth joint branch, so that no branch in flight is broken.
  - The accounts test at full counts did not end in 75 minutes a job; that is a task of its own.
- 2026-12-28T03:08Z blocked: The script that splits the files is read and accepted. It runs last on the sixteenth joint branch, once everything else is in it, so that no branch in work is broken by it.
- 2026-12-28T04:07Z Merged into the sixteenth joint branch (6dd1f0161). Every definition compared after the split: the same. Full run 52221675647.
- 2026-12-28T06:04Z checked: `list(integrity.TESTS)`, the record() IDs and the check names read from the syntax tree are the same before and after.
- 2026-12-28T06:04Z checked: `integrity_groups.py plan` prints the same for each half.
- 2026-12-28T06:04Z checked: A hand run of integrity.yml against an earlier base run's images gives the same IDs, results and check names.
- 2026-12-28T06:04Z done

## Result

On main with the sixteenth joint branch. The image tests' one large file is ten files by subject. The names, the plan and the checks are the same before and after, and a run by hand gave the same results.
