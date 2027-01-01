---
id: T3072
title: Files: copy and paste files and folders
status: in-progress
owner: apps-files
area: apps
created: 2027-01-01
updated: 2027-01-01T16:14Z
---

## Goal

The installed Files has no way to copy or move a file: no menu item, no key, no drag. Found in the sweep on image 40, 2027-01-01. New Folder, Rename, Move to Trash and opening are there.

The engine for it is largely written and decided: requests kept in Files’ database (D529), one window for all transfers (D550), the names of folder copies (D536), stopping one (D549), moves between disks (D548), drags (D563). What is missing is the way in. T797, T856, T1155 and T2283 wait for it.

First Copy and Paste inside the personal folder. Moving, dragging and other disks come after.

## Done when

- [x] What exists and what is missing is written down, with the smallest first piece that a person can use
- [ ] Copy and Paste in the Edit menu, by their keys and in an item’s menu copy files and folders from one folder to another, and an existing item is never replaced unasked
- [ ] A long copy shows its progress in the approved window (D550), and can be stopped
- [ ] Seen on an installed image, on both processors

## Log

- 2027-01-01T16:00Z started
- 2027-01-01T16:13Z Read and measured what is there. The queue copies files safely: a taken name, a full disk, a cancel and a kill left the existing and the destination as they should (runs 53163170323, 53163400120; 179 transfer tests pass on arm64, run 53163695792).
  - Nothing in the running app puts work in the queue. Folders are refused: no folder copy is written yet.
  - The approved transfer window and conflict rows are built and checked on kit/apps-transfer-zoom, never landed. Proposed first piece: bring them to today's code with Copy and Paste of files in the personal folder, then the folder copy.
- 2027-01-01T16:13Z checked: What exists and what is missing is written down, with the smallest first piece that a person can use
- 2027-01-01T16:14Z Plan read and accepted. What the owner approved in T797 (the window, the sidebar’s summary, a name that is taken, the question at Quit) is built on kit/apps-transfer-zoom and was never landed; it is brought over now, with Copy and Paste for files, for desktop 94. Folders follow at once, by a second agent: no folder copy is written yet.
  - Work cut off by a crash or a power loss leaves the original alone and no partial file. Files does not report it until the notice in T1689 is approved, though D524 asks for it. The record of it is kept.
- 2027-01-01T16:14Z Kit makes the clipboard for files for desktop 94 too (T3076), and its shape is agreed. So Files keeps no memory of its own of what was copied: the system’s clipboard is the one place, also between two windows, and a paste takes the file as it is at that moment.
