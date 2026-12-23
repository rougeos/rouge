---
id: T728
title: Files — Find where large folder listings spend time before the first rows
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:32Z
parent: T717
---

## Goal

T717 measured a median extra 241 ms to open 12,000 entries on a busy shared machine. Separate directory reads, state work, filtering, sorting, indexing and table preparation before changing scheduling.

Use the earlier paired approach with generated folders. Keep timing code in a disposable build and compare with the unchanged app. Report how much time the probe itself adds.

## Done when

- [ ] Measure small and large folders on the same host and distinguish CPU work from scheduling delays and waiting for I/O.
- [ ] Preserve first-frame correctness in initial opens, live changes and reopens. Include timer delays and limitations of the measurements.
- [ ] Recommend a first small change based on the timing breakdown or report what prevented isolation. Keep any production optimization on a separate task.
