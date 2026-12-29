---
id: T160
title: Cursors: the 8 kinds that still show the plain arrow
status: in-progress
owner: t160-cursors
area: kit
created: 2026-12-18
updated: 2026-12-29T04:31Z
blocked: Waiting for the owner's look at the sheet of shapes. The work is on main.
parent: T101
---

## Goal

The cursor set landed for a first version (T101) draws 17 of the 36 kinds of the CSS cursor list.

Of the other 19, 11 show a near one of ours: the one-way, column and row resizes show the two-way arrows, and no-drop shows not-allowed (desktop/compositor/docs/cursors.md).

These 8 have no near one and show the plain arrow:
- cell;
- vertical-text;
- move;
- all-scroll;
- zoom-in and zoom-out;
- dnd-ask;
- all-resize.

They are drawn in the same family, by the rules in kit/design/cursors.md, when something of ours needs them.

The owner, 2026-12-18: the set is "good enough for a v1. We'll tweak again after we get some miles on it."

## Done when

- [ ] The 8 kinds drawn by the rules of the set, hot spots set, on the review page beside the references; the owner has looked
- [x] Landed on main

## Log

- 2026-12-23T19:35Z reworded the goal; it was:
  - The cursor set landed for a first version (T101) draws 17 of the 36 kinds of the CSS cursor list: default, pointer, text, crosshair, grab, grabbing, the four two-way resizes, copy, alias, not-allowed, help, context-menu, progress and wait.
  - The other 19 (move and all-resize, the eight one-way resizes, col-resize and row-resize, all-scroll, no-drop, cell, vertical-text, zoom-in and zoom-out, dnd-ask) are drawn in the same family, by the rules in kit/design/cursors.md, when the framework's cursor work needs them.
  - The owner, 2026-12-18: the set is "good enough for a v1. We'll tweak again after we get some miles on it."
- 2026-12-23T19:35Z reworded item 1 of 'Done when'; it was: The remaining kinds drawn by the rules of the set, hot spots set, on the review page beside the references; the owner has looked
- 2026-12-23T19:35Z reworded the title; it was: Cursors: the 19 kinds not drawn yet
- 2026-12-28T20:33Z assigned: t160-cursors
- 2026-12-28T20:33Z started
- 2026-12-28T20:33Z Read the rules and the 17. Starting the 8 drawings in branch kit/t160-cursors.
- 2026-12-28T20:45Z Head 991f57eb3f: 6 new drawings (move shared by all-scroll and all-resize, vertical-text generated), theme rendered, checks seen red with move taken out. Sheet: build/t160/all-25-2x.png in the worktree. Desktop run going.
- 2026-12-28T21:00Z Desktop run 52381701960 red on parts 6 and 7 (both arches), 6 lines each, all move/all-scroll: the check's box table lacked move's 28 pt box. Fixed; second run started.
- 2026-12-28T21:19Z Desktop run 52384512801 on 830aff42bc read: 16 compositor parts PASS: 0 failed, arm64 and x86_64; 72 cursor lines for the new shapes; theme check PASS (23 cursors, 89 names). Ready to land.
- 2026-12-28T21:20Z Joined for the 66th build of the desktop, which was still open.
- 2026-12-28T21:20Z On kit/joint-66 (4f617a8a35), for the 66th. Unseen: dnd-ask and all-resize asked by a client (the probe client lacks cursor-shape version 2); the review page was built, not viewed.
- 2026-12-28T22:00Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:49Z checked: Landed on main
- 2026-12-28T22:49Z unblocked
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28. The owner's look at the sheet of shapes is what is left.
- 2026-12-29T00:29Z Finished and on main (5be55f4d74, d0ff97880f). Nothing left for the agent; waits for the coordinator to close it. dnd-ask and all-resize asked by a client remain unseen.
- 2026-12-29T00:29Z blocked: Waiting for the owner's look at the sheet of shapes. The work is on main.
- 2026-12-29T00:31Z blocked: Waiting for the owner's look at the sheet of shapes. The work is on main.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
