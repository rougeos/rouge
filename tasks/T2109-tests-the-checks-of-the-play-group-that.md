---
id: T2109
title: Tests: the checks of the play group that fail now and then
status: in-progress
owner: t-play-checks
area: os
created: 2026-12-27
updated: 2026-12-27T15:17Z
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
