---
id: T1127
title: Kit: weekly review of performance bottlenecks, the build side, week of 2026-12-21
status: in-progress
owner: ci-hosted-jobs
area: kit
created: 2026-12-24
updated: 2026-12-24T00:40Z
---

## Goal

The build side of this week's review of performance bottlenecks, begun early (the kit coordinator, 2026-12-24). The last one was T389.

From the runs of the last three days: where the time from an agent's push to its verdict goes.

- Waiting for a runner.
- Compiling.
- Tests.
- Repeats after a red that was not a fault.

The review changes nothing. It ends in a table and three proposals, and the coordinator reads the table before the work goes further.

## Done when

- [x] A table with counts and medians of where the time from a push to its verdict went, over three days of runs, with how it was taken
- [ ] The three changes that would take the most out, each with its measurement and what it would save

## Log

- 2026-12-24T00:40Z The table is with the kit coordinator. 500 kit and 231 desktop runs on branches over three days, 203 h and 46 h of waiting for a verdict.
  - Of kit's: tests 65%, compiling 18%, waiting for a runner 10%, containers and downloads 7%. Median verdict 24.5 min; shard 2 is the last job in 367 of 500.
  - 170 of the 500 were red, about 30 of them only in lines that were not the change's own (read by hand).
  - Proposed: five even shards with the unit tests apart from the pictures (27.7 to about 19.3 min); tests that start when the native module is there (about 2 min more); a wait that ends at the first red job.
  - The savings are worked out from job times, not tried.
- 2026-12-24T00:40Z checked: A table with counts and medians of where the time from a push to its verdict went, over three days of runs, with how it was taken
