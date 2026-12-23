---
id: T637
title: Files — Where should folder view settings live?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T07:17Z
parent: T117
---

## Goal

Choose how Files remembers the view people set for a folder when they revisit it.

Today the window database saves the current folder, selection and sort direction for restoration. A separate folder preference would apply across windows.

## Choice

If you sort one folder differently and visit it in a new window, should Files remember that choice?

I recommend a per-folder record in the Files SQLite database. It keeps your folders clean and works in read-only locations. Selection and navigation would stay specific to each window.

Folder metadata could travel with the folder on some filesystems, but would modify it. Window-only settings would follow the window from folder to folder.

1. Remember each folder in the private Files database
2. Keep metadata on each folder where supported
3. Use one default and keep changes local to the window

Lean: 1

## Answer

- 2026-12-23T07:17Z option 3: Use one default and keep changes local to the window; I'm wondering how we should approach this. I don't like the macOS way today. Maybe when you change the order it affects only the current folder in the current window, but then there's a save button next to it or something that makes it the default? Look at how other file explorers do this across various OSes and give me options.

## Done when

- [ ] Record the owner’s preference for folder views and keep it distinct from restoring a window.
- [ ] Identify the behavior to verify on reopening and renaming a folder.

## Log

- 2026-12-23T06:11Z started
- 2026-12-23T06:11Z asked: If you sort one folder differently and visit it in a new window, should Files remember that choice? I recommend a per-folder record in the Files SQLite database. It keeps your folders clean and works in read-only locations. Selection and navigation would stay specific to each window. Folder metadata could travel with the folder on some filesystems, but would modify it. Window-only settings would follow the window from folder to folder. (1: Remember each folder in the private Files database; 2: Keep metadata on each folder where supported; 3: Use one default and keep changes local to the window)
- 2026-12-23T07:17Z answered: option 3 (Use one default and keep changes local to the window); I'm wondering how we should approach this. I don't like the macOS way today. Maybe when you change the order it affects only the current folder in the current window, but then there's a save button next to it or something that makes it the default? Look at how other file explorers do this across various OSes and give me options.
- 2026-12-23T07:17Z The owner, 2026-12-23 UTC
  - “Use one default and keep changes local to the window”
  - “Maybe when you change the order it affects only the current folder in the current window, but then there’s a save button next to it or something that makes it the default? Look at how other file explorers do this across various OSes and give me options.”
  - Comparing how sort changes, explicit defaults, and revisiting a folder work across systems. The exact behavior remains open. No storage changes yet.
