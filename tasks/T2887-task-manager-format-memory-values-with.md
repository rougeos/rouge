---
id: T2887
title: Task Manager — Format memory values with consistent fraction digits
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-01T14:03Z
blocked: Is Task Manager’s Memory column easier to scan when every row shows one decimal place? The installed app drops the decimal for whole numbers. In the “Running apps” preview, the two Splice Room processes show 720.4 MB and 280.0 MB.
waiting: the owner
parent: T506
preview: canvas kit/t2887-memory: Apps/Task Manager/Running apps
---

## Goal

Task Manager displays memory values with inconsistent numbers of fraction digits across rows, which makes the Memory column confusing to scan.

Owner, 2026-12-30 (M1 Air on Image 34):

Task manager displays memory with different numbers of fraction digits, it's confusing.

Standardize memory formatting in Task Manager so rows use a consistent, predictable number of fraction digits (checking shared byte formatting conventions across Kit/intl and Apps, and keeping tabular column alignment clean).

## Thread

- 2026-12-31T07:26Z agent, iteration 1: Is the Memory column easier to scan with one decimal place on every row?
  - You pointed out that mixed precision was confusing on the Air. In this Task Manager preview, compare the two readings under Splice Room. The decimal points now line up at 720.4 MB and 280.0 MB.

## Done when

- [ ] Format all memory values in Task Manager with consistent fraction digits so rows scan and align cleanly (avoiding mixed precision like 1.2 GB vs 1.25 GB or 45 MB vs 45.3 MB in the same column).
- [ ] Add unit/rendering tests covering KB, MB, and GB memory values and land with the next Apps update.

## Log

- 2026-12-31T07:23Z started: The installed code formats every value in MB with at most one decimal place. Whole numbers lose the decimal. The column already uses numeric alignment. Show one decimal place throughout the column, including expanded processes, before changing the checks.
- 2026-12-31T07:24Z Kit’s formatSize, used in Files and Software, chooses units by size and drops trailing zeros. Task Manager already uses localized MB for app and process rows. Its CPU formatter keeps one decimal.
- 2026-12-31T07:24Z Set the MB formatter to one decimal. Changed one sample process to 720.4 MB so the expanded example also shows 280.0 MB and a 1,000.4 MB total.
- 2026-12-31T07:24Z Inspected Running apps offscreen at 2× in English and German, light and dark. The decimal separators line up in all 14 visible rows and each value fits. The coordinator has the preview for review.
- 2026-12-31T07:26Z preview: canvas kit/t2887-memory: Apps/Task Manager/Running apps
- 2026-12-31T07:26Z I checked the 2× preview at 2d7db28f40. Splice Room shows 1,000.4 MB and its two processes line up at 720.4 MB and 280.0 MB. The unit, unavailable dash and sorting logic are unchanged.
- 2026-12-31T07:26Z blocked: Is the Memory column easier to scan with one decimal place on every row?
- 2026-12-31T08:34Z blocked: Is Task Manager’s Memory column easier to scan when every row shows one decimal place? The installed app drops the decimal for whole numbers. In the “Running apps” preview, the two Splice Room processes show 720.4 MB and 280.0 MB.
- 2026-12-31T08:58Z I checked the installed comparison on arm64 image 34 and x86_64 image 35 in T506. For example, the latter showed 62 MB beside 84.8 MB. After review, check the new precision with search, reopening and a click while the readings change. Confirm the chosen row stays put under the pointer.
- 2027-01-01T14:03Z Seen on the M1 Air with image 40: Notes at 146 MB in Task Manager, the system says 100 MB shared fairly and 140 MB for its whole group.
