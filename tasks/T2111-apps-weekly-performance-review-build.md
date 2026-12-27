---
id: T2111
title: Apps weekly performance review — Build waits, Files and Software
status: done
owner: apps-perf-review
area: apps
created: 2026-12-27
updated: 2026-12-27T15:47Z
parent: T118
---

## Goal

Compare the cost of getting a change through the shared builds with what people wait for when opening Files and searching Software. Revisit T717 after the latest combined builds and the first streaming import.

Use recent local measurements, completed run records and generated examples. Keep installed results, headless checks and private trials separate.

## Done when

- [x] Measure recent build or queue waits with sample sizes and indicate where the time went. Distinguish a change waiting for a shared build from the time to run it.
- [x] Recompute representative user-visible costs from recent data for Files and Software. Rank a short list of bottlenecks with the expected benefit, evidence and a first check for each.

## Log

- 2026-12-27T15:27Z started: Tracing local build records and branch times to separate grouping, queue and execution. Recomputing Files and Software costs from existing samples.
- 2026-12-27T15:30Z Matched eight Apps handoffs to five combined builds, 37 through 41. The saved logs separate the first grouped revision, later replacements and the last checks. Build 40 also repeated one job inside the final run.
- 2026-12-27T15:32Z Eight changes took a median 117 minutes from handoff to the commit on main, including 18 minutes to their first recorded group commit and 83 minutes total before the successful run started. These medians overlap.
  - The five final runs took 28 minutes at the median. The plan started 8 to 10 seconds after the final commit, including dispatch. In the one saved run with creation time it took 3 seconds from creation to plan. A repeated x86_64 job added 21 minutes to that run.
- 2026-12-27T15:32Z checked: Measure recent build or queue waits with sample sizes and indicate where the time went. Distinguish a change waiting for a shared build from the time to run it.
- 2026-12-27T15:34Z Files showed all four intended names by key on the first confirmed frame in 16 of 16 hosted openings. The CPU request took 108 ms in a fresh process and 27 ms on reactivation at the median. The installed x86_64 comparison timed the first frame only.
  - For Software, three generated 3,429-app replacements took a median 22.0 ms to reach both headless readers. A term change directly after replacement took about 1.2 ms. No service, installed reader or screen was included.
- 2026-12-27T15:35Z The late diagnostic in T1978 joined the second attempt of build 38. Counting that ninth change brings the handoff-to-main median to 92 minutes, with 52 minutes before the successful run. The initial eight show how much the sample matters.
  - Earlier builds 34b and 36 took under five seconds from recorded push to the first plan log. The 28-minute remote queue seen once in T717 used a different path.
- 2026-12-27T15:37Z Ranked next checks in order of measured opportunity.
  - 1. Verify required test inputs before the full combined run. Group 38 had 33 minutes between attempts. The share recoverable by finding a missing input early is uncertain.
  - 2. Measure correct Files rows on installed cold and retained opens. The hosted CPU trial had a paired 82 ms gap. Older large-folder checks added hundreds of milliseconds with substantial variation.
  - 3. Compare Software refresh writes with both readers active. A separate trial saved 7 to 9 ms for three local edits and about 1 ms or less after widespread reordering.
- 2026-12-27T15:37Z checked: Recompute representative user-visible costs from recent data for Files and Software. Rank a short list of bottlenecks with the expected benefit, evidence and a first check for each.
- 2026-12-27T15:37Z The offline calculation reproduced the saved figures exactly. Replay with python3 -B build/t2111/review.py. Methods, source records and limits are in build/t2111/README.md. No new build or product change.
- 2026-12-27T15:39Z I reproduced the full calculation against the original logs and commits. The 33 minutes between starts in group 38 include other work. I flagged the missing test player to Kit. T2117 covers installed Files observations and T2116 compares catalog writes with two readers.
- 2026-12-27T15:41Z done
- 2026-12-27T15:47Z Kit had already added the T555 player check in c9bc39ab2. I ran the Programs case of plan_test.py. It passed, including the simulated omission in the three lists. No additional player check is needed.

## Result

I replayed the weekly review against saved build logs and product samples. Eight initial changes took a median 117 minutes to main, including 83 minutes before the successful run. The five final runs took a median 28 minutes. Counting one late diagnostic drops the first two figures to 92 and 52 minutes.

T2117 checks the first correct Files listing on the installed launcher. T2116 compares catalog updates while both search views are active. The review and measurement limits are in specs/apps-review-2026-12-27.md.
