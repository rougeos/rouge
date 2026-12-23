---
id: T586
title: Compositor check: the frame-time line is not judged on hosted runners
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T23:47Z
---

## Goal

The compositor check's frame-time line (six windows, one fullscreen, on the GPU path) was not judged in the last three hosted runs in a row: 51184538993, 51194994800 and 51199689024, all 2026-12-22. Each time the check found the runner loaded (it waited 14 to 20% of the time) and stepped aside, as it is written to.

A line that never judges on the machines that run it checks nothing. The figures it printed were far inside the bound each time (mean about 2.4 ms, p95 about 3 ms, against 16.7 ms).

## Done when

- [ ] How often the line was judged over the last twenty hosted runs, counted from their logs
- [ ] The line judges on a hosted runner as it is: either its own measure of load is made honest about what a frame needs (the frames were fifty times inside the bound while it said 'loaded'), or it judges with the margin the load leaves and says so; no bound loosened without the argument
