---
id: T1929
title: Files — Check a folder sort change with two open windows
status: in-progress
owner: Files navigation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:59Z
parent: T637
---

## Goal

Use a private replay of the Files navigation and window state on main to test reading a folder’s sort order on entry. Compare active windows, fresh visits, a restart and replacement under an old path. Treat the Downloads preset as changeable and keep view mode independent.

Identify which existing folder identity survives a rename and which cases still require a decision. Use generated folders only. No product or design changes.

## Done when

- [ ] Show one window changing its sort while a second stays put, a third opens, and the second leaves and returns. Compare Reset in Downloads with an ordinary folder.
- [ ] Report rename, path reuse and restore evidence and what would require new storage or Kit support. Keep any trial private.

## Log

- 2026-12-27T02:57Z started: Comparing current Files state with a private trial that reads the folder sort on entry. Keeping the Downloads reset separate from the view inherited by a new window.
- 2026-12-27T02:59Z Files on main saves a window’s direction and orders rows by name. Changing folders keeps that direction. A fresh window starts ascending.
  - The replay will compare this with reading a private sort record on entry and check view inheritance separately.
