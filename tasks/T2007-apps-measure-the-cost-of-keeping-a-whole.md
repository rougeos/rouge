---
id: T2007
title: Apps — Measure the cost of keeping a whole board for area notifications
status: done
owner: Apps listener reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:39Z
parent: T1873
---

## Goal

Six active area subscriptions read the full board even after T1880. Measure whether keeping less of each task in memory would help. Use isolated generated tasks, including mixed area and named subscriptions. Keep the working tool and all live subscriptions intact.

## Done when

- [x] Compare the current tool and a small private alternative for memory and time with a board of the current scale. Include tasks changing area, unread messages, named tasks outside the area, partial writes, quiet and rollback.
- [x] Repeat the measurement and show Kit any material saving with the limits of the example.

## Log

- 2026-12-27T08:32Z started: Inspect the listener’s cached records. Compare current and reduced readers in separate processes on the same generated inputs.
- 2026-12-27T08:33Z The area and mixed readers cache entire documents before checking scope. Comparing two private projections that still read every file. One drops completed bodies only. The other also keeps just the relevant log lines and sections for open tasks.
- 2026-12-27T08:35Z The initial controls matched all ordered events, cursor fields, retry results and first-seen counts in 19 passes each for area, area plus named, and named-only readers.
  - Changing the body and title of a done task sent no new completion. Reopening it delivered the revised answer and the unseen owner note once.
- 2026-12-27T08:36Z All three readers matched across 19 passes in each of three scopes, including an edit while done and a reopen. Memory pressure reached warning after generating the larger fixture. Pausing runs while preparing the isolated review diff.
- 2026-12-27T08:37Z The larger fixture exposed a mistaken assertion in the trial. A named task that was already finished reports completion once on the first pass. The corrected 100-task control matched all four readers, including the proposed diff, and verified that other consumers keep the full text.
- 2026-12-27T08:37Z On one generated board with 2,000 tasks of 8 KiB, 76% finished, the current reader held 52.94 MiB. Keeping just the fields for completed tasks held 34.77 MiB. The same approach via a wrapper held 34.73 MiB.
  - The first read and notification pass took 167 ms for the current reader and 130 ms for the proposed patch. The wrapper took 195 ms, so the timings do not establish a speed gain.
  - Also trimming open tasks reached 27.39 MiB and 233 ms on first read. This duplicates parsing rules. The smaller change avoids those assumptions and leaves the scan for coordinator needs alone.
- 2026-12-27T08:37Z The proposed listener-only diff passed the generated cursor checks, including updated finished tasks and a full reread after reopening. It applied in check mode against tools/task blob 286ef999a. While finished the current listener reads fields and carries the previous completion mark. It needs no log count.
  - Replay with bash build/t2007/replay. Notes, done.patch and measure.log are in build/t2007 for the coordinator. These are generated inputs and direct reader calls. They do not measure actual board contents, concurrent cursor writes or notification delivery.
- 2026-12-27T08:37Z checked: Compare the current tool and a small private alternative for memory and time with a board of the current scale. Include tasks changing area, unread messages, named tasks outside the area, partial writes, quiet and rollback.
- 2026-12-27T08:39Z I compared the proposed patch with the exact source and repeated the generated trial. Both readers agreed across 19 passes in each of three scopes. Keeping just the fields of a finished task reduced the measured footprint from 52.61 to 34.73 MiB. The first pass took 116 and 123 ms respectively. The two runs do not establish a speed gain.
  - Six active area subscriptions measured 315 MiB combined. The example suggests about 107 MiB could be saved across those six. Kit has the small patch and replay in T2010. Live savings remain unmeasured.
- 2026-12-27T08:39Z checked: Repeat the measurement and show Kit any material saving with the limits of the example.
- 2026-12-27T08:39Z done

## Result

On 2,000 generated tasks, releasing the text of finished tasks saved about 18 MiB per area listener. All observed messages and saved positions matched. Kit T2010 covers the tool change and the measurement on the project board.
