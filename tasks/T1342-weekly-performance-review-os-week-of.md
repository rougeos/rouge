---
id: T1342
title: Weekly performance review, OS: week of 2026-12-24
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T08:37Z
---

## Goal

The week's look at what is slow, in the build system and in the product, due by 2026-12-28. It ends in a ranked list of cuts, each with its measurement.

Already measured and waiting for it:
- The Mac, 2026-12-24 08:36Z: 98 % busy, half of it system time, the disk at 400 MB/s. Two agents were each sealing a test image for a virtual machine. One sealed disk for each commit, shared by clone, would save most of it.
- A service unit that breaks a rule is found 43 minutes into a run, by the step after the build. The same check on the unit files in the lint job would find it in 4 minutes.
- The accounts part O takes 30 to 40 minutes against 21 to 28 before.
- A branch's run beside a run of main with a new desktop pin compiles everything again by itself.
- The time from an update's restart until the machine is back: to be read on the test PC at its next update (left over from T092).

## Done when

- [ ] Each point above is measured again or dropped with its reason, and the machine's own times are beside last week's
- [ ] The ranked list is in the repository, and what is worth doing is a task

## Log

- 2026-12-24T08:37Z reworded the goal; it was:
  - The week's look at what is slow, in the build system and in the product, due by 2026-12-28. It ends in a ranked list of cuts, each with its measurement.
  - Already measured and waiting for it:
  - The Mac, 2026-12-24 08:36Z: 98 % busy, half of it system time, the disk at 400 MB/s. Two agents were each sealing a test image for a virtual machine. One sealed disk for each commit, shared by clone, would save most of it.
  - A service unit that breaks a rule is found 43 minutes into a run, by the step after the build. The same check on the unit files in the lint job would find it in 4 minutes.
  - The accounts part O takes 30 to 40 minutes against 21 to 28 before.
  - A branch's run beside a run of main with a new desktop pin compiles everything again by itself.
  - One password change after an update, from the start to being back: to be read on the test PC at its next update.
