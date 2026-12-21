---
id: T359
title: CI: a third behaviour shard, and the four slowest groups of checks read for waiting time
status: in-progress
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-21T16:51Z
---

## Goal

Every kit run's verdict waits for the slowest job, and that job has grown from 14 to 15 minutes to about 21.

Measured by the coordinator on 2026-12-21 from the log of behaviour-2 (arm64) in main's run 50832421139: 1305 s in all, 20 s of set-up, the rest in the parts. By group of checks: lists 302 s, selection-shape 156 s, window-motion 155 s, motion-set 120 s, selection-lines 73 s, fade 57 s, reload 49 s, animated-number 46 s, and about 325 s over twenty smaller groups. The shard has gained about ten parts since the 14 to 15 minutes were measured on 2026-12-18.

The cut: a third shard, so that no behaviour job runs longer than the conformance job (about 13 minutes), and a look at the four slowest groups for time that is waiting and not checking.

## Done when

- [ ] The parts of shard 2 split over two shards by measured time, the partition check passing, the new job in the workflow's behaviour matrix on both architectures
- [ ] A run on the branch where no behaviour job takes more than 13 minutes; the verdict's time before and after, in the log
- [ ] For lists, selection-shape, window-motion and motion-set: where their time goes (starts of the app, fixed sleeps, renders), and any cut that changes no check, each with its saving measured
- [ ] kit/docs/ci.md and the working rules' figure corrected by the coordinator at landing
