---
id: T1171
title: Checks: the test library makes its run folder when it is first used, not when it is imported
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-24
updated: 2026-12-24T04:19Z
blocked: Work finished and accepted. Waits for the joint tree's run and its landing by the coordinator; the run is also the first to have the new test in the workflow's unit job.
---

## Goal

The library that the checks start apps with makes its run folder as soon as it is imported. In a work folder with a long path that folder lies in the system's shared temporary folder.

So a plain test that only imports the library leaves an empty folder behind on whatever machine it runs on, the owner's Mac among them. The rule is that nothing of ours goes there.

## Done when

- [x] Importing the library makes no folder and no file; starting an app makes the run folder, short enough for a socket's path as today.
- [x] A plain test holds it, and it is seen to fail with today's code. The parts that use the folder without starting an app still find it.

## Log

- 2026-12-24T02:00Z started
- 2026-12-24T02:01Z Written on kit/t1171-run-folder (e139fcff8), from kit/joint-g0. The library's two folders, the run folder and tests/results, are made when their names are asked for and when an app starts.
  - The plain test (tests/ci/run_folder_test.py, 4 checks, in the unit job) makes no folder itself. With today's library all four fail, the first with the folder that importing made; with the new one all pass, and no folder is left on the machine.
  - One hosted job is running (gh-51487639137): the parts that use the folder without starting an app, and those that go by its path, each from a checkout with neither folder.
- 2026-12-24T02:19Z The hosted job passed (gh-51487639137, arm64, on e139fcff8): importing the library leaves neither folder.
  - Each part then ran from a checkout with neither: launcher-pools, start-failures and older-bundle, which start no app of the library's, assistive, images, settled, prototypes-settled, menu-exit, shell, the prototypes' checks and the scroll bar's conformance. 513 PASS lines, no FAIL, UNJUDGED or WAIT.
  - Not run: the macOS checks and the benches, which ask for the folders in the same way.
- 2026-12-24T02:19Z checked: Importing the library makes no folder and no file; starting an app makes the run folder, short enough for a socket's path as today.
- 2026-12-24T02:19Z checked: A plain test holds it, and it is seen to fail with today's code. The parts that use the folder without starting an app still find it.
- 2026-12-24T02:39Z In the joint tree (d2bd2d65c), unchanged; its four checks pass there.
- 2026-12-24T04:19Z blocked: Work finished and accepted. Waits for the joint tree's run and its landing by the coordinator; the run is also the first to have the new test in the workflow's unit job.
