---
id: T2795
title: Checks: the blur's cost is compared with room for how much it varies
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T18:52Z
---

## Goal

The check that the blur's steps add up to about what the blur adds to a frame was red once in Build 81's last run on x86_64, and passed at the repeat with 0.61 against a lower bound of 0.60.

Seven readings that passed, on both processors, stand between 0.61 and 0.86; the red one was 0.55. The compositor's code was the same in the last three runs. The bound is too near, and the check will go red by chance again.

## Done when

- [ ] The bound stands on the spread of at least ten runs on each processor, or the check compares something steadier
- [ ] It is still red when a step of the blur is left out of the count

## Log

- 2026-12-30T18:52Z A second check of the same kind was red once on main's run of the 81st build, arm64, and green at the repeat with the same sources: a pass suddenly 6 ms long is too late once (T1390): 0 too late, 42 that had waited. Take both in this task.
