---
id: T2529
title: The updater's tests move out of the program
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T03:27Z
---

## Goal

The tests of rouge-update are a file of their own, and no longer part of every computer.

The weekly review (T1389) found 2,757 of its 6,113 lines to be its own tests. The installer's tests are outside already.

When: after the twenty-fourth joint branch, the kernel's branch and the boot loader's (T2351) are on main, because all three change this file.

## Done when

- [ ] The tests are in os/tests and load the program as it is; the program has none
- [ ] The same checks by name and number before and after, and one planted fault is found
