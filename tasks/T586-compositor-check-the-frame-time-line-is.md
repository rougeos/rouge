---
id: T586
title: Compositor check: the frame-time line is not judged on hosted runners
status: done
owner: t451-window-align
area: kit
created: 2026-12-22
updated: 2026-12-23T11:35Z
---

## Goal

The compositor check's frame-time line (six windows, one fullscreen, on the GPU path) was not judged in the last three hosted runs in a row: 51184538993, 51194994800 and 51199689024, all 2026-12-22. Each time the check found the runner loaded (it waited 14 to 20% of the time) and stepped aside, as it is written to.

A line that never judges on the machines that run it checks nothing. The figures it printed were far inside the bound each time (mean about 2.4 ms, p95 about 3 ms, against 16.7 ms).

## Done when

- [x] How often the line was judged over the last twenty hosted runs, counted from their logs
- [x] The line judges on a hosted runner as it is: either its own measure of load is made honest about what a frame needs (the frames were fifty times inside the bound while it said 'loaded'), or it judges with the margin the load leaves and says so; no bound loosened without the argument

## Log

- 2026-12-23T10:43Z assigned: t451-window-align
- 2026-12-23T10:43Z started
- 2026-12-23T10:45Z Counting. Nine of the last desktop runs that built the compositor were on disk: 51254381001 to 51306201420, all 2026-12-23.
  - On those nine the line (six windows, one fullscreen, GPU path) was judged 6 times and stepped aside 3 times. Every other frame-time line, on both renderers, was judged 9 times of 9.
  - First finding: each time it stepped aside, the check itself counted 4.0 of the runner's 4 cores free. It stepped aside for the wait alone (11 to 13% against the 10% allowed), not for a busy machine.
  - The margin is 5 to 6 times (p95 about 3 ms against 16.7 ms), not fifty.
  - Older runs are fetched one call each to reach twenty.
- 2026-12-23T10:49Z checked: How often the line was judged over the last twenty hosted runs, counted from their logs
- 2026-12-23T10:49Z The count: over the last twenty desktop runs that built the compositor (51164162441 to 51306201420), the line was judged 9 times and stepped aside 11 times. Runs that built nothing are left out.
  - every other frame-time line, both renderers: judged 20 of 20
  - on all twenty this line was 5.1 to 5.8 times inside its bound: p95 2.89 to 3.28 ms against 16.7
  - The cause, from the same logs: the wait it measures is not load.
  - The check counted 3.9 to 4.0 of 4 cores free on every run, so other programs used a tenth of a core at most, while the compositor's main thread waited 11 to 20% of the time when the line stepped aside.
  - Most of that wait can only be behind the compositor's own threads: the software GPU path draws on every core, and the wait is read for the main thread alone. With pixman, which has no such threads, it is 0%.
  - The runs that waited more drew faster, not slower (2.53 ms on average against 2.71).
  - Not known: why this scene waits more than the other GPU scenes (1 to 3%). Nothing was measured per thread.
  - The proposal is with the coordinator; the check is not changed yet.
- 2026-12-23T10:49Z blocked: Waiting for the coordinator's word on the proposal (message 4994), before the check is changed. The change also builds on T609's, which is not on main yet.
- 2026-12-23T10:50Z unblocked
- 2026-12-23T10:50Z The coordinator's word (message 4996): both rules, for all five frame-time lines, in one function. An UNJUDGED line must show why: the p95, the bound, what must come off, and the other programs' processor time. The README says that why this scene waits more is not known.
  - A correction to the goal above: the figures were 5 to 6 times inside the bound, not fifty. The count is in the entry of today's twenty runs.
  - T609 is on main (94f50e1a2); the change is built on it.
- 2026-12-23T10:52Z Built: 29cfca076 on kit/t586-frame-line, from the main that has T609. Not run against a compositor yet: the hosted run judges it.
  - one function for the five frame-time lines: a pass inside the bound whatever the load; over it, unjudged only when other programs ran for at least what must come off the slowest frames, on a machine the old test calls loaded
  - every such line now also prints how long other programs ran; one over its bound prints what must come off
  - a small step, frame_rule, feeds the rule 11 made-up cases and reads one unjudged line. It is plain Python and was run on the Mac: all pass, and 12 breaks of the rule, one at a time, each fail at least one
  - no bound changed. The 6,000-subsurface line keeps its own test, with the reason in the code
  - the README has the rule, what it can get wrong, and that why this scene waits more is not known
  - The separate MEASURE line of the two hundred stuck windows is gone: the verdict line has the same figures.
- 2026-12-23T10:52Z The coordinator read 29cfca076 and accepted it (message 5009). Desktop run 51314101186 judges it, in a joint tree with T609's branch (7565bc2fb).
  - Two lines decide: the verdict of the fullscreen scene on the GPU path, and the other programs' time beside the wait. If the second says the cause is wrong, the README's sentence on the wait goes before it lands. Nothing is pushed to the branch until then.
- 2026-12-23T11:03Z checked: The line judges on a hosted runner as it is: either its own measure of load is made honest about what a frame needs (the frames were fifty times inside the bound while it said 'loaded'), or it judges with the margin the load leaves and says so; no bound loosened without the argument
- 2026-12-23T11:03Z Judged on a hosted runner: desktop run 51314101186 (7565bc2fb, the joint tree with T609) is green in all four parts, read by the coordinator (message 5050).
  - six windows, one fullscreen, on the GPU path: PASS, mean 2.58 ms, p95 3.09 ms against 16.7, waited 11% of the time. The old rule would have stepped aside
  - other programs ran 0 ms in the 260 ms measured, against about 29 ms of waiting: the wait is the compositor's own, so the README's sentence stays
  - the twelve frame_rule lines pass, and none of the ten frame-time lines is unjudged
  - That 0 ms is coarse: the system counts processor time in steps of 10 ms, and a figure below zero is shown as 0. It is still well under the 29 ms.
  - The coordinator lands it after T609's branch. Left for a later change: a README line with these figures.
- 2026-12-23T11:35Z done

## Result

On main: a slow frame in the compositor's check is judged by what else ran on the machine at that moment, and the line says so. Seen in the hosted run with the security context's work.
