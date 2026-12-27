---
id: T1838
title: Settings — Keep Large Files accurate when a later batch repeats a row
status: done
owner: Settings storage agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:24Z
parent: T802
---

## Goal

The earlier shortlist comparison kept the first row for each ID. The revised report in T1822 discards all rows with a repeated ID and marks the reading partial. Check what this means when Settings shows only the largest few files.

Use generated report rows in memory and compare with the full report at 10fc45b07. This is a report calculation only. No folder scans, account data, services or preview changes.

## Done when

- [x] Include a top row repeated in the last batch, repeats outside the shortlist, invalid sizes, ties across batches, and partial or canceled readings. Compare the leading rows, omitted rows and coverage with the full report.
- [x] Give a private example that matches the revised report, with a clear count of the rows and IDs it must keep. State the cost of refilling a vacated place and whether a single bounded pass can establish a whole result.

## Log

- 2026-12-26T23:18Z started
- 2026-12-26T23:19Z T1407 checks IDs only against the current shortlist and skips invalid sizes first. T1822 counts all IDs before validating sizes. A repeated top row can now vacate a place, and a repeated smaller row can change coverage without changing the leaders.
  - I will compare the original shortlist with the full Settings result and an in-memory candidate retaining every distinct ID.
- 2026-12-26T23:20Z The old two-row shortlist kept a repeated leader and reported complete. The full report instead returned the two tied rows behind it and marked coverage partial. A repeated smaller row could also erase the only evidence of overflow.
  - With seven leaders repeated at the end, the revised result promoted the original ranks 8 through 14. All 65,536 IDs were retained in the private comparison.
- 2026-12-26T23:21Z Two replays matched all 176 full-report comparisons, including original row references, ties, valid omissions, rejected rows and coverage. Three cancellation points published nothing.
  - One late repeat required revisiting all 65,536 retained IDs in this example. Ranking seven rows alone cannot guarantee coverage or refill after arbitrary later repeats. The direct report and private comparison had similar timings. For already available rows, prefer the full report followed by a slice.
  - The bounded in-memory replay is in build/t1838. No folder scan or Files handoff was exercised.
- 2026-12-26T23:21Z checked: Include a top row repeated in the last batch, repeats outside the shortlist, invalid sizes, ties across batches, and partial or canceled readings. Compare the leading rows, omitted rows and coverage with the full report.
- 2026-12-26T23:21Z checked: Give a private example that matches the revised report, with a clear count of the rows and IDs it must keep. State the cost of refilling a vacated place and whether a single bounded pass can establish a whole result.
- 2026-12-26T23:24Z I repeated all 176 comparisons and matched the saved results. The last batch removed the first seven leaders. Refilling visited all 65,536 retained IDs. The median times were 7.89 ms for the full report and 7.94 ms for the candidate on this input.
  - Use the full report and take its leading rows when all rows are already available. This trial made no measurements of folder traversal.
- 2026-12-26T23:24Z done

## Result

The candidate matched 176 full-report comparisons. Exact ranking after late repeats still required retaining all distinct IDs. Keep the full report for supplied rows.
