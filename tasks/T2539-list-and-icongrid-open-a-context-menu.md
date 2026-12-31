---
id: T2539
title: List and IconGrid — Open a context menu for the item under the pointer
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:33Z
parent: T2536
---

## Goal

Files needs the same row menus as Table (T1670) to rename in Large Icons (IconGrid) and the current pane of Columns (List). Select Notes, then secondary-click Music. The menu must target Music. Opening on blank space must never rename Notes.

Please support the same ContextMenu and CommandContextMenu around either control, including the keyboard, scrolling and an item in edit.

## Done when

- [x] The menu receives the correct item keys with a pointer and the keyboard, and cannot act on stale selection after scrolling or changing folders.
- [x] Check secondary press on an unselected item, several selected items, blank space and an active edit in each control, and share the commit with Apps for T2536.

## Log

- 2026-12-29T04:45Z assigned: t2539-row-menus
- 2026-12-29T04:45Z started
- 2026-12-29T04:48Z Interface pushed on kit/t2539-row-menus (13caed974a): the same menus around List and IconGrid; types and 282 plain tests pass. Next: canvas entries and the behavior check.
- 2026-12-29T04:51Z Canvas entries, docs and the behavior part row-menu-items are pushed (337c434428); hosted jobs gh-52451848400 (arm64, two faults) and gh-52451872634 (x86_64, pictures).
- 2026-12-29T06:03Z Finished on kit/t2539-row-menus, head b2cb9a91b8, base be9236cd06.
  - Behavior parts: 850 pass, 0 fail, 0 unjudged on arm64 (gh-52457717768) and x86_64 (gh-52457735190). Pictures on x86_64: 1419 pass, 0 fail (gh-52457751064).
  - Seen red: blank space acting on the old selection; the menu's keys kept by position.
  - Not verified: by hand in a window, macOS, right to left, a screen reader's menu command on List and IconGrid, a whole workflow run. Sharing the commit with Apps is left to the coordinator.
- 2026-12-29T06:03Z checked: The menu receives the correct item keys with a pointer and the keyboard, and cannot act on stale selection after scrolling or changing folders.
- 2026-12-29T06:08Z Read, both pictures looked at, and joined into kit/joint-70. 850 lines pass on each processor, none red.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-29T09:53Z checked: Check secondary press on an unselected item, several selected items, blank space and an active edit in each control, and share the commit with Apps for T2536.
- 2026-12-30T05:33Z done

## Result

Lists and icon grids open a menu for the item under the pointer, as tables do. On main with the 70th build (6ef2b4a888).
