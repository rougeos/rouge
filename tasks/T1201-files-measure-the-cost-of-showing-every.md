---
id: T1201
title: Files — Measure the cost of showing every transfer while closing
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:22Z
parent: T856
---

## Goal

T1196 found that a progress reader can delay the end of the session after Files has finished preparing a selection. A full read at admission took 111 ms, followed by 71 ms to read the same 100,000 jobs when closing.

Measure the cost of each reader step. Compare a small change on the reviewed queue with keeping the code as it is. Preserve the shared reading used by compact, combined and separate windows.

## Done when

- [ ] Separate the cost of building rows, freezing and grouping them, delivering changes and stopping. Compare the same workload with and without readers. Include small transfers and a large group with two earlier jobs.
- [ ] Check a bounded alternative with generated data. Keep synchronous results, visible conflicts, correct rates and immediate cancellation. Report the smallest worthwhile change, its measured cost and any outstanding limits. Leave production and the current design unchanged.

## Log

- 2026-12-24T03:22Z started
