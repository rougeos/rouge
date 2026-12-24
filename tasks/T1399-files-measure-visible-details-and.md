---
id: T1399
title: Files — Measure visible details and sorting in a large folder
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:43Z
parent: T1130
---

## Goal

T1391 can request details for individual rows. First names, visible sizes and sorting by date or size have different costs. Measure those costs before connecting all three views to the same source.

Use the generated folders from T1130. Compare a short visit, a scroll, a return and a full sort with two readers. Keep the window and view preferences out of the trial.

## Done when

- [x] Measure time to the first names, outstanding reads and memory with 12,000 names. Check a change or departure while reads are pending. Verify the results against the original names and measurements.
- [x] Determine whether a shared visible row subscription is enough and what sorting needs. Give a repeatable measurement with the limiting step and a check that plain visits still avoid per-entry reads.

## Log

- 2026-12-24T10:36Z started
- 2026-12-24T10:37Z The reviewed code groups lookups in batches of 24. A later subscription to a name already waiting does not move it forward.
  - Measuring actual full-folder demand against a caller that feeds shorter rounds. A separate held-response control will count reads and directory handles after scrolling or leaving.
- 2026-12-24T10:39Z Twelve disjoint groups were started with the first lookup reply of each held. The reviewed reader kept 12 pins, and reached 23 during final checks after release. All closed. No departed reader received a result.
  - The 12,000-entry sort accepted a new visible request at lookup 25. It delivered those tail rows at lookup 12,000. Feeding the same scan in groups of 24 delivered them by lookup 72. Checking heap pressure separately.
- 2026-12-24T10:40Z Five warm Mac comparisons on 12,000 names checked every exact row and both sorted orders. Plain listing took 15.18 ms median and no child lookups. Two readers shared 24 lookups in 0.63 ms.
  - When scrolling near the end, queuing the whole sort at once delayed those rows by 163.29 ms median. Feeding the same scan 24 names at a time took 0.78 ms for those rows and 166.63 ms for the full scan.
  - Two readers observing all names held about 10.5 MB of JavaScript heap including caller closures, released on departure. Static timing runs excluded delayed watch events from fixture creation. A replacement used its real event.
  - Keep shared subscriptions for visible rows. Feed a sort in small groups, avoid a full set of subscriptions per window, and discard the order when its listing retires. T1400 covers the slow-read bound.
- 2026-12-24T10:40Z checked: Measure time to the first names, outstanding reads and memory with 12,000 names. Check a change or departure while reads are pending. Verify the results against the original names and measurements.
- 2026-12-24T10:40Z checked: Determine whether a shared visible row subscription is enough and what sorting needs. Give a repeatable measurement with the limiting step and a check that plain visits still avoid per-entry reads.
- 2026-12-24T10:43Z I reproduced the twelve held directory handles, followed by zero after release. A full request delayed details near the end by a median 177.5 ms. Submitting 24 at a time reduced that wait to 0.65 ms. Sorting took about 1.7 ms after reading the metadata.
  - Keep full sorting work in short rounds so visible rows get their turn. T1400 covers the outstanding handles.
- 2026-12-24T10:43Z done

## Result

The order of metadata reads had more effect than sorting. Give visible rows priority when adding size and date sorting. The T1400 change limits outstanding reads while the visible rows change. The window remains in design review.
