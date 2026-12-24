---
id: T1127
title: Kit: weekly review of performance bottlenecks, the build side, week of 2026-12-21
status: in-progress
owner: ci-hosted-jobs
area: kit
created: 2026-12-24
updated: 2026-12-24T01:41Z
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
- 2026-12-24T00:45Z A correction: about 30 red runs of kit and 13 of the desktop were said to be not the change's own. That was by the lines' names, and wrong. Read one by one, it is about 11 for kit (5 by chance, 6 from a fault that came with main or a joint tree) and about 9 for the desktop (6 and 3).
  - `tasks.title-bar-window-reported` was right in all seven runs: each branch had added a field to the window's report. holds them.
  - The three proposals do not rest on that count. The coordinator takes all three: first a wait that ends at the first red job, then the shards, then the tests that start with the module.
- 2026-12-24T00:45Z The task of the line `tasks.title-bar-window-reported` is T1140; the entry above lacks its id.
- 2026-12-24T00:47Z The first of the three is on kit/ci-wait-first-red (3cb4ad481): a wait ends at the first red job and names what still runs; `wait --rest` is the wait of before. The tool's 16 tests pass, and the two new ones are red with each of three faults put in. Not seen yet on a real run that turns red during a wait.
- 2026-12-24T01:12Z Third change, measured again before it is written: the build goes on 75 s after the native module when the renderer is carried, 136 to 147 s when it is compiled (six builds since T959), not the 2.4 min I gave: most builds of that sample had the scrolling tool's old link of 93 s.
  - A job of its own for the rest would cost each run a place and 40 s of setup. Trial instead: the rest beside the module, in the same job (hosted runs 51480069711 and 51480106437, three orders, two rounds each).
  - The second change (five shards, unit apart from the pictures) is committed on kit/t1127-shards, not pushed: it waits for the sixth tree.
- 2026-12-24T01:35Z The trial of the third change is read (hosted runs 51480069711 and 51480106437, two rounds an order). Until everything is built, arm64 and x86_64: as now 220 and 217 s, the system helper beside the module 193 and 200 s, everything beside it 184 and 198 s.
  - The runner's four processors are the limit. Both runners were slow (the module in 120 s, against 70 to 75 s in the two newest warm runs).
  - Written on kit/t1127-shards, not committed: the system helper beside the module, no change to the workflow. Whether a second build job is worth its extra runner for about 1 min is asked of the kit coordinator.
- 2026-12-24T01:41Z The kit coordinator took way 1 (the system helper beside the module); the second build job is left out and goes into the review's page as worked out on paper.
  - Added at its word: kit.yml and kit-job.yml fetch the built files and the compositor with os/tools/ci-get-artifact. Tried in two hosted jobs (51484324721, 51484338784): 50 MB in 2.1 and 4.2 s, 14 MB in 1.6 and 2.0 s, the module in place. No stall came in them, so opening one again rests on the tool's own self-test.
  - It asks the API twice a file, about 26 calls in a run's arm64 half; the jobs' shared budget is 15,000 an hour and 385 were used.
  - All four commits wait on kit/t1127-shards, not pushed, for the sixth tree.
