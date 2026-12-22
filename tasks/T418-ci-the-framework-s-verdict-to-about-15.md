---
id: T418
title: CI: the framework's verdict to about 15 minutes
status: in-progress
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:08Z
---

## Goal

The framework workflow's verdict goes from about 18 minutes to about 15.5.

From the weekly performance review (T389), four cuts that only move the verdict together, because the four test jobs are even:
- our crates are compiled twice in the build (the module, then the scroll trace tool): once, or in a job beside the build, saves 1.2 minutes of every run;
- the prototypes' pictures are 7.5 of the pictures job's 12.3 minutes and grow with every design round: take them at one scale;
- the clean-install check draws all 291 entries twice to prove that they load: load them, and draw one a file;
- move one part from the first behaviour shard to the third.

The tested module must stay the shipped one, and nothing that is checked today stops being checked: each cut says what fault would now be seen later, and where.

## Done when

- [ ] The verdict's time on three runs after the change against three before, read from the runs; the tables in kit/docs/ci.md hold the new figures (they have drifted: pictures 12.3 minutes where the table says 4 to 6, conformance 12.8 where it says 9 to 10).
- [ ] For each cut, what is no longer drawn or run and which other check still covers it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:45Z started
- 2026-12-22T05:08Z Iteration 1, run 50975446325 on kit/t418-verdict 5e2bb1e9: green, every check passing.
  - From push to the last arm64 result: 16.8 min, of which 72 s was behaviour-3 and unit-pictures waiting for a runner.
  - Jobs: build 4m01s; conformance 10m56s; unit-pictures 9m13s; behaviour-1 10m43s; behaviour-2 12m16s; behaviour-3 11m16s.
  - Before (T416's run 50971817578, the same day): build 4m00s; conformance 12m50s; unit-pictures 9m15s; behaviour-1 12m04s; behaviour-2 10m10s; behaviour-3 10m34s.
  - Moving tasks to shard 2 overshot: shard 2's components took 10m21s this run (lists 338 s, windows 149 s, motion-set 119 s), plus tasks 1m29s.
  - Iteration 2: tasks back to shard 1, settled (about 33 s) from shard 1 to shard 2, switch stays in shard 3. Expected: shard 1 about 11.6, shard 2 about 11.3, shard 3 about 11.3 min.
