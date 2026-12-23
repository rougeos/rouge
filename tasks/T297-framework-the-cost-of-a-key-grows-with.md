---
id: T297
title: Framework: the cost of a key grows with the window's node count; make a commit cost what changed
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-21
updated: 2026-12-23T22:44Z
blocked: Waits for the next port of the renderer: its figures are read again there, and macOS is measured then with a macOS job (the coordinator, 2026-12-23). The branch kit/t297-key-cost is in the fifth tree; nothing is left to do before the port.
---

## Goal

Found by T293 (2026-12-21): the cost of one typed key grows with everything the window holds, not with what changed.

Measured in the macOS test VM, the Tasks app with a long task selected (13,524 renderer nodes, of which a key changes about 70):
- 10.9 ms of frame work a key at the median, 17 worst;
- the renderer's own split: view 4.1, commit 10.0, layout 0.2, text 0.1, paint 3.9, apply 1.5 ms. On Linux the same shape: 8.4 ms, of which 2.7 ms is our view.

Where it goes: the renderer's commit walks every reused node, and a memo hit beside the changed path walks every memo nested inside it.

T293 fixes the app's side (far fewer nodes).

This task is the framework's side: a change in our fork of the renderer so that a commit costs what changed, with a check that typing in a field beside 400 list items costs about the same per key as beside none.

## Done when

- [ ] The check 'typing beside 400 items costs about the same as beside none' exists, fails before and passes after
- [ ] Per-key frame work in the long case, before and after, on Linux and macOS

## Log

- 2026-12-23T19:36Z assigned: t642-table-pictures
- 2026-12-23T19:36Z assigned: t642-table-pictures
- 2026-12-23T19:39Z started
- 2026-12-23T19:39Z Taken from the table of old tasks; first today's figures. A small app has a field beside nothing, 400 rows, 1,600 rows, and 400 rows in ten boxes; a key changes the field alone.
  - A hosted job types 40 keys in each, twice, and reads the renderer's own split of each key's frame: view, commit, layout, text, paint (gh-51421243325).
  - This says how the cost grows, not how fast a machine is: hosted runners differ from each other.
- 2026-12-23T19:42Z The first job gave no figures (gh-51421243325): the renderer now takes a threshold of 0 as not set, and sends slow interactions only.
  - The Tasks app's own typing measurement, from T293, has the same setting, so it has given no split since. Both its scripts are put right on this branch.
  - Measured again with a threshold it accepts, and with our own record of each frame beside it (gh-51421923268).
- 2026-12-23T19:46Z Today's figures, Linux arm64, a hosted runner, median of 31 keys in each case, two turns (gh-51421923268). A key's frame work, and the renderer's nodes in the window:
  - nothing beside the field: 0.6 ms, 21 nodes
  - 400 rows: 1.1 and 1.5 ms, 1,621 nodes
  - 1,600 rows: 2.5 and 2.9 ms, 6,421 nodes
  - 400 rows in ten boxes: 1.2 and 1.4 ms, 1,631 nodes
  - So the cost still grows with what the window holds: 0.3 to 0.4 ms for each 1,000 nodes, about three quarters of it in the renderer's commit and the rest in the view. Every node beside the field is walked again, though it is reused.
  - It is less than what this task was written from (10.9 ms with 13,524 nodes, in the macOS VM), but another machine and another app, so the two are not compared.
  - A 60 Hz frame holds 16.7 ms: at this rate 1,600 rows take about a sixth of it.
- 2026-12-23T19:46Z blocked: stands behind T1001 (coordinator's order); today's figures are in the log
- 2026-12-23T19:49Z blocked: Waits for the renderer's next port. Measured on 2026-12-23: a key's frame costs 0.6 ms beside nothing, 1.1 to 1.5 ms beside 400 rows and 2.5 to 2.9 ms beside 1,600. The repair is a change to the heart of the renderer and is not worth carrying today.
- 2026-12-23T19:50Z unblocked
- 2026-12-23T19:50Z The coordinator, 2026-12-23: not now. A key beside 1,600 rows costs under 3 ms, and the repair would be a patch to the heart of the renderer that every port has to carry.
  - The measurement goes into the repository as a hand-run bench, tests/bench/key_cost.sh, and into the port's steps (kit/patches/rune/README.md, step 3).
  - The task stays open and is read again at the next port, on macOS too, by a macOS job.
  - Both items stay unticked: 400 rows still cost twice as much as none.
- 2026-12-23T19:55Z The bench ran once as it will be run by hand (job gh-51423502137, hosted, arm64), on a slower runner than the first figures:
  - a key's frame work beside nothing 0.8 and 0.9 ms, beside 400 rows 1.7 and 2.2, beside 1,600 rows 4.3 and 5.1, beside 400 rows in ten boxes 1.8 and 2.1
  - so figures of two runners are not compared, only two pins on one runner, as the port's step says
  - The Tasks app's own typing measurement did not run: it looked for its task in the part of the list on the screen, and the board is longer than that now. Repaired with the way the held-typing check already used, now one function for the three scripts; running again.
- 2026-12-23T19:58Z The Tasks app's typing measurement works again (job gh-51424411105, hosted, arm64), and the held-typing check, which shares its way to a task, gives 12 passes, 0 failures.
  - The job itself ends red for a fault of my job's script: its last line filters a log and finds nothing left to print.
  - A key's frame work in the Tasks app over the real board:
  - a short question 1.9 ms (694 nodes, 1.4 of it in the renderer's commit)
  - a long question with a log of 400 entries 3.7 ms (3,970 nodes, 2.7 of it in the commit)
  - Ready for the fifth tree: kit/t297-key-cost, head a8a3e9e39d. The macOS script has the same repair and was not run.
  - Waits for the next port of the renderer.
- 2026-12-23T21:38Z blocked: Waits for the next port of the renderer: its figures are read again there, and macOS is measured then with a macOS job (the coordinator, 2026-12-23). The branch kit/t297-key-cost is in the fifth tree; nothing is left to do before the port.
- 2026-12-23T22:44Z The cost of a key, measured, and its check are on main in 46cf4d2fe. It waits for the renderer's next port.
