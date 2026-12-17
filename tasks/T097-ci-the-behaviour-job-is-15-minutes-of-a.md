---
id: T097
title: CI: the behaviour job is 15 minutes of a 20 minute run; split it
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T22:20Z
---

## Goal

Measured 2026-12-17: a green run of the framework's checks takes a median of 20 minutes, and the behaviour job alone is about 15 (the components suite 12m56s, the Tasks app 0m59s, the worker 0m43s, the rest setup), where kit/docs/ci.md still says about 7. Every landing waits for one such run on the combined tree, so this job sets how fast work lands. Split the components suite into parallel jobs (by group of checks, each with its own session) so that a run is bounded by the build plus the longest shard, and correct the doc.

## Done when

- [ ] The behaviour checks run in parallel shards on both architectures; no check lost (the count of PASS lines is the same as before the split).
- [ ] A green run's time before and after, measured on at least five runs.
- [ ] kit/docs/ci.md and the pointer in AGENTS.md state the measured times.
- [ ] Checked by the coordinator and on main.
