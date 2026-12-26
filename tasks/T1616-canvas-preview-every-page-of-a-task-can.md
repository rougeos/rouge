---
id: T1616
title: Canvas preview: every page of a task can be reached
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T16:04Z
parent: T131
---

## Goal

The owner, 2026-12-26, in the thread of T131: "The tabs at the top of canvas with the different options don't scroll, so I can't see the new pages you added."

A task's preview shows one tab for each page the task names, in one row. With many pages the row is wider than the window and the last tabs cannot be reached.

The window also opens on the page that was looked at last, so a new page at the front of the list is not what the owner sees.

## Done when

- [ ] With more than three pages the toolbar shows a menu of them, and every page can be chosen in a narrow window
- [ ] When a task's list of pages has changed, the preview opens on the first of the new list

## Log

- 2026-12-26T16:04Z The check of the preview's menu runs now: six pages are a menu inside the window, each is in it, the fifth is shown, and other pages open on their first. Two lines of the check itself were wrong (it closed the window before the choice was saved, and read the three side-by-side pages by the wrong kind of element); repaired, and running again three times.
