---
id: T1500
title: Tests: integrity.py is split along its groups
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T20:27Z
parent: T1389
---

## Goal

The shared harness (arguments, results, VM and disk helpers) goes to integrity_lib.py, and the tests move word for word into a file each for session, play, sleep, development door and product credentials. integrity.py keeps TESTS and main.

When: after the open branches that touch integrity.py have landed or their owners are told.

## Done when

- [ ] `list(integrity.TESTS)`, the record() IDs and the check names read from the syntax tree are the same before and after.
- [ ] `integrity_groups.py plan` prints the same for each half.
- [ ] A hand run of integrity.yml against an earlier base run's images gives the same IDs, results and check names.
