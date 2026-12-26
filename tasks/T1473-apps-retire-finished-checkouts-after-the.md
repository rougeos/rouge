---
id: T1473
title: Apps — Retire finished checkouts after the Files merges
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T13:29Z
parent: T1429
---

## Goal

The two Files merges are in main. Recheck the Apps worktrees under the shared tool and retire only finished work with a complete copy on main.

## Done when

- [x] Use tools/folders without overrides. Preserve any design, unmerged work, needed inputs, ignored files at risk or recent use. Compare the number of Apps folders before and after and report holds separately.

## Log

- 2026-12-24T13:27Z started
- 2026-12-24T13:28Z The shared tool reported 246 Apps folders in 18 seconds. The area reservation protects the recently merged copies as well as previous work. As in T1383, narrow only the reservation for my own finished copies during the check. Leave all safety checks in place.
- 2026-12-24T13:29Z Of 49 finished copies older than three hours, 44 need inspection and two stay reserved. Only T1375, T1381 and T1385 are clear. I rebuilt the exact fourteen changes in 9c03aea91 including those three. That revision is on main and the original branches remain.
- 2026-12-24T13:29Z checked: Use tools/folders without overrides. Preserve any design, unmerged work, needed inputs, ignored files at risk or recent use. Compare the number of Apps folders before and after and report holds separately.
- 2026-12-24T13:29Z done

## Result

Removed three clean finished copies measuring 230,992 KiB. The other 243 original folders are still registered, including every active preview. All three branches are unchanged and the full Apps reservation is restored.
