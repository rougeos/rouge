---
id: T1101
title: Store — Measure search preparation as local catalogs arrive
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:17Z
parent: T508
---

## Goal

The Store needs to work for thousands of apps. T995 timed a complete search. T1065 now prepares search each time another local source arrives. Measure the time between a source becoming available and a usable search, including work repeated for earlier sources.

Use generated local entries, the real controller and isolated Linux runs. Exclude live service and UI work.

## Done when

- [x] Compare one, two, four and eight enabled sources, keeping total listings fixed and then keeping listings per source fixed. Report the longest delay, cumulative preparation and normal query time with sample counts.
- [x] Check result order, identities and counts against a full preparation, including a late source sorting first. Identify the measured bottleneck and smallest justified next change or report that none is needed.

## Log

- 2026-12-23T23:14Z started
- 2026-12-23T23:14Z Pinned f5c756ef4. Testing 5408 total rows and 2704 rows per source to align with T995 at two sources. Holding the first source until last while the second slot drains. Separating unchanged controller timing from a diagnostic breakdown of repeated normalization and display sorting.
- 2026-12-23T23:15Z Nine unmodified runs per case. At 5408 rows, one source took 9.51 ms and eight took 30.23 ms cumulatively. At 21632 rows across eight sources, first and last medians were 4.36 and 34.60 ms, total 148.60 ms. Median query 0.88 ms. A separate instrumented run attributed 107.42 ms to display sorting and 39.22 ms to key preparation. Comparing preordered inputs before recommending action.
- 2026-12-23T23:16Z checked: Compare one, two, four and eight enabled sources, keeping total listings fixed and then keeping listings per source fixed. Report the longest delay, cumulative preparation and normal query time with sample counts.
- 2026-12-23T23:16Z Two baseline series, 18 starts and 216 queries per case. At 5408 total listings the median cumulative ms for one, two, four and eight sources were 10.20, 12.76, 19.42 and 32.96. At 2704 per source they were 4.66, 12.43, 41.30 and 157.41.
  - At eight large sources, first and last took 4.45 and 35.49 ms, longest 45.19. Query median 0.89, p95 1.61 ms. Preordering the generated inputs separately reduced median last to 24.01, longest 51.01.
  - All 420 order and identity comparisons per pass agreed with fresh full preparation, including a shared ID and late first result. Eight sources processed 97344 rows for 21632 results. Trial stable merging of per-source display order next, retaining catalog order for search and the same listing objects.
- 2026-12-23T23:16Z checked: Check result order, identities and counts against a full preparation, including a late source sorting first. Identify the measured bottleneck and smallest justified next change or report that none is needed.
- 2026-12-23T23:16Z blocked: Waiting for Apps review of latency and the proposed comparison.
- 2026-12-23T23:17Z Verified the archive against f5c756ef4 and repeated the unmodified run. Median publication for the last of eight catalogs took 46.37 ms with 21,632 rows and the median query took 1.04 ms. The 97,344 processed rows include 75,712 repeats.
- 2026-12-23T23:17Z done

## Result

Measured repeated sorting as the largest cost across eight generated catalogs. The final publication took a median 35.49 ms over 18 starts and 46.37 ms in a separate replay. Queries were around 1 ms. The measurements exclude disk reads, parsing and the visible page.
