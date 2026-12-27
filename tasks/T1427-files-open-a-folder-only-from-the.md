---
id: T1427
title: Files — Open a folder only from the current listing
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:21Z
parent: T776
---

## Goal

When a second browser renames the parent, a displayed folder can refer to the previous directory until refresh. Make Open use the listing the person actually saw.

## Done when

- [x] The T1424 same-name, file and absent replacements cannot navigate or change history from the invalidated listing.
- [x] Opening a folder from an unchanged listing or the refreshed replacement still works. Record the focused checks.

## Log

- 2026-12-24T11:56Z started
- 2026-12-24T11:58Z Both Open routes share FilesTable’s callback. Preparing a focused mounted browser regression with a stale read, same-name directory, file and missing row. A valid new listing should become usable as soon as it commits.
- 2026-12-24T12:00Z The new mounted regression entered Project/Pictures on the unchanged code despite the stale parent. The guarded controller passed the focused group. Isolating the new test from an earlier command host setup before checking the generated two-browser replay.
- 2026-12-24T12:01Z The mounted standalone regression fails on 59361cc84 and passes with the guard. In the two-window replay, both routes stayed at Project with Pictures selected and no Back step in all six stale cases. Both unchanged and refreshed controls opened the right child and returned via Back.
- 2026-12-24T12:01Z checked: The T1424 same-name, file and absent replacements cannot navigate or change history from the invalidated listing.
- 2026-12-24T12:01Z Checked Files types, whitespace and 177 focused Mac cases. 164 passed, 13 skipped, none failed. The first 37 two-window records matched T1424 exactly.
  - The guard is synchronous and adds no filesystem read. A change the cache has yet to observe remains outside it. Live selection still follows the same name after a new listing commits.
- 2026-12-24T12:01Z checked: Opening a folder from an unchanged listing or the refreshed replacement still works. Record the focused checks.
- 2026-12-24T12:01Z blocked: Waiting for Apps review of the four-file patch and replay in build/t1427.
- 2026-12-24T12:02Z My replay failed before the correction. The same command and row callbacks now leave the old location and history alone on all six stale presses. Both unchanged and refreshed listings still open. Reviewed and signed 20a7de653 for the next combined checks. A change the cache has yet to observe is outside this guard.
- 2026-12-24T12:02Z blocked: Reviewed. Awaiting the combined Linux checks and merger into main.
- 2026-12-24T12:03Z I applied the four signed paths over 9c03aea91 on the current Kit. The new mounted check and all 849 other applicable tests passed on Linux arm64 in 21.8 seconds. The two no-helper cases skipped.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z blocked: T1435 is checking the five reviewed changes together in 51586620078 at 080c3257c. Awaiting both Linux results and comparison on main.
- 2026-12-24T13:21Z unblocked
- 2026-12-24T13:21Z Verified 20a7de653 in the combined change 080c3257c. Run 51586620078 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at efb00ccaa with that build. T1435 records the jobs.
- 2026-12-24T13:21Z done

## Result

Files checks that a folder is still from the current listing before opening it. A replaced parent leaves the browser where it was. Landed in efb00ccaa.
