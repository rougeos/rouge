---
id: T1127
title: Kit: weekly review of performance bottlenecks, the build side, week of 2026-12-21
status: in-progress
owner: ci-hosted-jobs
area: kit
created: 2026-12-24
updated: 2026-12-24T00:10Z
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

- [ ] A table with counts and medians of where the time from a push to its verdict went, over three days of runs, with how it was taken
- [ ] The three changes that would take the most out, each with its measurement and what it would save
