---
id: T1670
title: Table — Open a context menu for the row under the pointer
status: queued
owner: unassigned
area: kit
created: 2026-12-26
updated: 2026-12-26T13:40Z
parent: T771
---

## Goal

Files needs app actions on the row where a person opens the context menu. Select Notes and secondary-click Music. Move to Trash must target Music or be unavailable there, even if the previous selection was Notes.

Table supplies selection and open callbacks. A ContextMenu around the whole table has no row key. Guessing from window coordinates also risks treating the heading or a blank area as a row after scrolling.

## Done when

- [ ] A secondary click on a row identifies it by key for the menu. Opening over the header or blank space cannot offer the previous row’s actions. Check after scrolling and reordering.
- [ ] Document how the menu relates to selection and keyboard invocation. If a row disappears before the action, the same position cannot silently target another row.
