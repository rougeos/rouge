---
id: T1508
title: Image: four small cuts from the performance review
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T21:57Z
parent: T1342
---

## Goal

Four small cuts from the week's performance review, in one change so that they cost one build.

What each is worth is in os/docs/perf-review/2026-12-24.md. None of them unblocks anyone, so they ride along with a change that builds the image anyway.

## Done when

- [ ] The firmware updater looks for a newer catalogue once a day, not every hour, and still at the first start after a day off
- [ ] The Nvidia image does not carry the firmware of the driver it never loads (114 MB), and its other layers are still shared with the base image
- [ ] The account service's memory limit counts swap too, as every other unit of ours
- [ ] The printer database (127 MB) and the translations of programs that nobody sees are looked at: what needs them, and what of them can go
