---
id: T1201
title: Files — Measure the cost of showing every transfer while closing
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:32Z
parent: T856
---

## Goal

T1196 found that a progress reader can delay the end of the session after Files has finished preparing a selection. A full read at admission took 111 ms, followed by 71 ms to read the same 100,000 jobs when closing.

Measure the cost of each reader step. Compare a small change on the reviewed queue with keeping the code as it is. Preserve the shared reading used by compact, combined and separate windows.

## Done when

- [x] Separate the cost of building rows, freezing and grouping them, delivering changes and stopping. Compare the same workload with and without readers. Include small transfers and a large group with two earlier jobs.
- [x] Check a bounded alternative with generated data. Keep synchronous results, visible conflicts, correct rates and immediate cancellation. Report the smallest worthwhile change, its measured cost and any outstanding limits. Leave production and the current design unchanged.

## Log

- 2026-12-24T03:22Z started
- 2026-12-24T03:23Z The queue caches frozen rows for waiting jobs and discards them when cancellation changes each job. The shared reader then scans the entire snapshot again to freeze rows and to decide whether a clock is needed. Measuring this path separately from per-window grouping on 2182591b6.
- 2026-12-24T03:25Z The first 100,000-item comparisons found one real subscription for three views. Before grouping, the shared row loop took most of the read. Closing discarded all cached waiting rows and rebuilt them as canceled. Preparing rows earlier helped the first loop, but added work to groups canceled before admission, and to runs without readers. Testing a smaller change and verifying rates, conflicts and cancellation.
- 2026-12-24T03:28Z At 100,000 items on Linux arm64, closing took a median 12 ms without the reader and 77 ms with it. Reader runs ranged from 64 to 118 ms. The prior 229 ms stall did not recur in these four runs.
  - Producing and freezing each row took 21 ms on admission and another 21 ms at closing. The extra shared freeze pass took 3–4 ms per update. With two active jobs and three synchronous projections, grouping cost 33 ms then 9 ms. Those views shared one snapshot per update. The real hook test observed all three ended groups, without an installed desktop.
- 2026-12-24T03:28Z checked: Separate the cost of building rows, freezing and grouping them, delivering changes and stopping. Compare the same workload with and without readers. Include small transfers and a large group with two earlier jobs.
- 2026-12-24T03:28Z Keep 2182591b6. Preparing rows in advance moved the first cost into every batch. It increased median reader shutdown to 100 ms and also charged partial and unseen groups. Copying seven fields directly gave mixed results within guest variation. Freezing every row in the queue broke the editable conflict-copy check.
  - The signed source and the two compatible alternatives passed 173 checks each, scoped types and structure. The rejected trial passed 172 and failed one. No partially prepared group appeared in the subscriber, no late write began and committed bytes survived. Scratch only, no visible change. Session timing on installed hardware remains outside this evidence.
- 2026-12-24T03:28Z checked: Check a bounded alternative with generated data. Keep synchronous results, visible conflicts, correct rates and immediate cancellation. Report the smallest worthwhile change, its measured cost and any outstanding limits. Leave production and the current design unchanged.
- 2026-12-24T03:28Z blocked: Waiting for Apps coordinator review of the measurement and recommendation to keep the current reader.
- 2026-12-24T03:32Z The coordinator replayed the signed code with 100,000 files. With the three React hooks I measured 57 ms to acknowledge the simulated shutdown. A shared reader alone took 89 ms.
  - Forcing all three groups to recalculate synchronously reached 308 ms and 285 ms with two earlier jobs. The earlier 229 ms sample is a repeatable risk. This demanding simulation differs from React scheduling. Keep measuring at the real window handoff.
- 2026-12-24T03:32Z done

## Result

Keep the shared reader in 2182591b6. Row construction dominated reading the 100,000 jobs twice during shutdown. Eager preparation and a different copy strategy gave inconsistent results. An alternative that froze every row broke conflict editing.

A repeat with three mounted hooks took 57 ms. Forcing each group to update synchronously still exceeded 200 ms. T856 retains the installed check.
