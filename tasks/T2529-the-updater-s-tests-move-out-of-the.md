---
id: T2529
title: The updater's tests move out of the program
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T15:39Z
---

## Goal

The tests of rouge-update are a file of their own, and no longer part of every computer.

The weekly review (T1389) found 2,757 of its 6,113 lines to be its own tests. The installer's tests are outside already.

When: after the twenty-fourth joint branch, the kernel's branch and the boot loader's (T2351) are on main, because all three change this file.

## Done when

- [ ] The tests are in os/tests and load the program as it is; the program has none
- [ ] The same checks by name and number before and after, and one planted fault is found

## Log

- 2026-12-29T10:38Z started
- 2026-12-29T10:38Z Moving the updater's tests into os/tests; local branch only.
- 2026-12-29T11:00Z Done on a local branch: the tests are in os/tests, the same 701 check names on Linux, planted faults found, check-sources green. Not pushed.
- 2026-12-29T11:06Z The updater's tests are a file of their own and no longer in the image. The same 701 checks run as before, in about half the time on Linux. Read and merged into image 26's branch.
- 2026-12-29T15:39Z Built and in image 28, whose full run is going. It closes when that image is on main.
