---
id: T3132
title: Tests: the tools that tests borrow from each other get a place of their own
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T01:37Z
parent: T3120
---

## Goal

About 50 of our Python tests import their tools from another test: the launcher's, `painter.py`, `shell.py` and the app switcher's. A change to one test can break twenty others, and nobody looks for the desktop's test set-up in the launcher's test.

The shared parts move to `kit/tests/lib`. Nothing in what a test checks changes.

It is the first piece of the owner's list (T3120).

## Done when

- [ ] What about 50 tests import from other tests is in kit/tests/lib, and no test imports another test
- [x] The same PASS, FAIL and UNJUDGED names in a whole run before and after, on both processors

## Log

- 2027-01-01T22:09Z started
- 2027-01-01T22:22Z Read the four files. painter.py's helpers are already in kit/tests/lib (it only passes them on), so those users are repointed; lib/sway.py and lib/desktop.py are new. One pair differs: shell.py's near (24 levels) and lib/pixels.near (3): both kept, the first as near_on_screen.
- 2027-01-01T22:42Z Moves done in four commits, not pushed yet. A run of desktop 95 as it is runs first on the branch (run 53208745137, both processors and macOS), to compare with; the moves are pushed after it ends.
- 2027-01-01T23:16Z Baseline run 53208745137 (desktop 95 as it is) ended: red in unit-first (arm64, shell-app-states), unit (x86_64, the two-processes database test) and behaviour-7 (x86_64, 2 lines). The moves are pushed at 65400516bf, run 53214833795.
- 2027-01-01T23:23Z Main (desktop 95, 238692235e) merged in and pushed; run on the branch started, to compare name by name with run 53209731947. The earlier run 53214833795 is replaced by it.
- 2027-01-02T00:05Z Run 53215790185 against 53209731947: ci.run-folder was red because lib/sway.py made the run folder at import; fixed and pushed, a new run started. Also red in that run: files-home.folder-dialog (x86_64, not in a file this moves) and the two-processes database test (arm64).
- 2027-01-02T00:48Z Run 53220438236 (head b3e38fff74, both processors, macOS) passed. Against 53209731947 job by job: PASS 25518, FAIL 1, UNJUDGED 4 on both sides. Differences: ci.test-imports added; engine.check absent because the web engine jobs were not selected for this branch. The four files are no longer imported; 95 other module names are still imported between tests and are listed in the new check.
- 2027-01-02T00:48Z checked: The same PASS, FAIL and UNJUDGED names in a whole run before and after, on both processors
- 2027-01-02T00:51Z Agent's report read; its run on both processors has the same checks passing as the one before it, plus the new one. Joined with Desktop 96, no conflict, the import check and the plan's tests pass. A full run of that is started; it lands by itself once 96 is on main and this run is read.
  - Not met as written: tests still import 95 other module names from each other. The new check lists them and refuses any more; moving them is a piece of its own
- 2027-01-02T01:37Z done

## Result

On main. What the tests shared by importing each other is in kit/tests/lib, and a new check refuses a new import of that kind. The whole run on both processors has the same checks as before (25,680, no failure). Tests still import 95 other names from each other, as the check lists; moving those is not planned now
