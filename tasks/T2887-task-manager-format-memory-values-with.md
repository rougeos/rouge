---
id: T2887
title: Task Manager — Format memory values with consistent fraction digits
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T07:23Z
parent: T506
---

## Goal

Task Manager displays memory values with inconsistent numbers of fraction digits across rows, which makes the Memory column confusing to scan.

Owner, 2026-12-30 (M1 Air on Image 34):

Task manager displays memory with different numbers of fraction digits, it's confusing.

Standardize memory formatting in Task Manager so rows use a consistent, predictable number of fraction digits (checking shared byte formatting conventions across Kit/intl and Apps, and keeping tabular column alignment clean).

## Done when

- [ ] Format all memory values in Task Manager with consistent fraction digits so rows scan and align cleanly (avoiding mixed precision like 1.2 GB vs 1.25 GB or 45 MB vs 45.3 MB in the same column).
- [ ] Add unit/rendering tests covering KB, MB, and GB memory values and land with the next Apps update.

## Log

- 2026-12-31T07:23Z started: The installed code formats every value in MB with at most one decimal place. Whole numbers lose the decimal. The column already uses numeric alignment. Show one decimal place throughout the column, including expanded processes, before changing the checks.
