---
id: T1616
title: Canvas preview: every page of a task can be reached
status: done
owner: t1943-canvas-paths
area: kit
created: 2026-12-26
updated: 2026-12-27T10:41Z
parent: T131
---

## Goal

The owner, 2026-12-26, in the thread of T131: "The tabs at the top of canvas with the different options don't scroll, so I can't see the new pages you added."

A task's preview shows one tab for each page the task names, in one row. With many pages the row is wider than the window and the last tabs cannot be reached.

The window also opens on the page that was looked at last, so a new page at the front of the list is not what the owner sees.

## Done when

- [x] With more than three pages the toolbar shows a menu of them, and every page can be chosen in a narrow window
- [x] When a task's list of pages has changed, the preview opens on the first of the new list

## Log

- 2026-12-26T16:04Z The check of the preview's menu runs now: six pages are a menu inside the window, each is in it, the fifth is shown, and other pages open on their first. Two lines of the check itself were wrong (it closed the window before the choice was saved, and read the three side-by-side pages by the wrong kind of element); repaired, and running again three times.
- 2026-12-26T16:13Z The check of the preview's menu is green three times over (gh-51972131279), and red when the page chosen is not kept. It takes 21 s. In the twenty-ninth build.
- 2026-12-26T16:56Z checked: When a task's list of pages has changed, the preview opens on the first of the new list
- 2026-12-26T16:56Z On main in 3e1d44944, the whole runs green (kit 51975667918). Checked at the preview's own window size: six pages are a menu that lists each, the fifth can be chosen, three stay side by side, and a new list opens on its first page.
  - A narrow window has not been tried, so the first item stays open.
- 2026-12-27T09:01Z assigned: t1943-canvas-paths
- 2026-12-27T09:01Z started
- 2026-12-27T09:10Z Item 1 tried at the smallest window (420x400) and larger: every page could be chosen, but at 420 the appearance switch covered all but 8 points of the pages menu (the thread keeps 340 points). Repair on kit/t1616-preview-narrow (9abfc6678): the focused canvas's window stops at 720x400. Check in apps/canvas/test/focus.py, seen red without the minimum; hosted gh-52085948559 passed (8 checks, types, closing ends the app). Right to left not tried: the layout does not map it yet.
- 2026-12-27T09:14Z Item 1 was a fault at the smallest window and is repaired: the preview's window goes no narrower than 720 points. Pictures before and after looked at; joined into the fortieth joint branch.
- 2026-12-27T10:41Z checked: With more than three pages the toolbar shows a menu of them, and every page can be chosen in a narrow window
- 2026-12-27T10:41Z done

## Result

Every page can be chosen from the menu, and a new list opens on its first page. The preview's window stops at 720 points, where the menu is clear of the light and dark switch. On main in 0f3579fca with the fortieth version, the whole runs green on both processor types and on macOS (kit 52090782158, desktop 52090795296).
