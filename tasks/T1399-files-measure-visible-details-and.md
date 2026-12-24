---
id: T1399
title: Files — Measure visible details and sorting in a large folder
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:37Z
parent: T1130
---

## Goal

T1391 can request details for individual rows. First names, visible sizes and sorting by date or size have different costs. Measure those costs before connecting all three views to the same source.

Use the generated folders from T1130. Compare a short visit, a scroll, a return and a full sort with two readers. Keep the window and view preferences out of the trial.

## Done when

- [ ] Measure time to the first names, outstanding reads and memory with 12,000 names. Check a change or departure while reads are pending. Verify the results against the original names and measurements.
- [ ] Determine whether a shared visible row subscription is enough and what sorting needs. Give a repeatable measurement with the limiting step and a check that plain visits still avoid per-entry reads.

## Log

- 2026-12-24T10:36Z started
- 2026-12-24T10:37Z The reviewed code groups lookups in batches of 24. A later subscription to a name already waiting does not move it forward.
  - Measuring actual full-folder demand against a caller that feeds shorter rounds. A separate held-response control will count reads and directory handles after scrolling or leaving.
