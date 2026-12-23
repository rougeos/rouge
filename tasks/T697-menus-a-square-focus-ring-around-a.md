---
id: T697
title: Menus: a square focus ring around a context menu after a key press
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T10:37Z
---

## Goal

A menu never has a focus ring around it.

On macOS a square blue ring shows around our own rounded context menu after a key press (seen on 2026-12-23 in the pictures of T624's run, the path every Mac window uses today). By reading, the menu's list takes the focus and does not turn the renderer's default ring off.

The owner's rule is that a list with a clear selection of its own needs no outline when it has the keyboard, and a ring drawn for something rounded follows its corners.

## Done when

- [ ] The cause named, and every other element that takes the focus without a look of its own found by a search, not by eye
- [ ] Fixed in the library, with a picture check that fails without it, on Linux and in the macOS job's context menu
- [ ] A run read, landed, changes.md if an app's author can notice

## Log

- 2026-12-23T09:00Z started
- 2026-12-23T09:05Z Cause found by reading; the fix is on kit/t697-menu-ring, not built yet.
  - The menu's rows take the focus and say nothing about how they show it. The renderer then draws a ring of its own, blue and 3 pt wide, as soon as a key that navigates is pressed.
  - It is not macOS's alone: the rule and the blue are the same on Linux. No Linux picture showed it because the canvas draws a menu that has no keyboard focus, and the checks that press keys in a menu read the tree, not a picture.
  - Fix: the rows turn that ring off, since the highlighted row shows the focus. The surface a web view is drawn in does too, unless the app gives it a ring; it had the same fault, by reading.
  - Checks: a new part, menu-ring, compares a menu's picture before and after Down and Up (context menu, menu, select, menu bar, a surface; light and dark). The macOS check gets the same step. A rule in the style tests fails for any component that takes the focus without saying how it shows it; it fails on the menu without the fix.
  - The search: one remote job draws every canvas entry with that ring forced on and painted magenta, and lists who has it. The job is in the shared machine's line.
- 2026-12-23T10:03Z First remote job (20261223-090507-b869, at 37bca604e): the fault is on Linux too and the fix removes it, but my own check was wrong in three places, so it is not green.
  - Without the fix, 1,194 to 1,758 pixels differ around the context menu, a menu, a select's list and a menu bar's menu, light and dark, after Down and Up. With it, none. I looked at the pictures: a square blue ring, then none.
  - The check failed all the same: it counted recorded frames, and the recorder records none without a watch list. It now asks that Down alone moves the highlight, which proves the keys arrived.
  - The surface I had added to the list checks' app stopped that app from starting (the CPU painter draws no surface), so 'tables' failed too. That app is as on main again; the surface has a small app of its own, on the GPU path.
  - The search drew nothing; why is not known, my job kept no output. It now runs first, outside the checks' session, and prints its output if it fails.
  - A second job is submitted with all three.
- 2026-12-23T10:23Z In the coordinator's joint run 51308578790 (kit/joint-train-1223g at 6778469aa: arm64, x86_64, macOS), which runs menu-ring and, for the first time, the macOS step. The coordinator reads it.
  - My second remote job (20261223-100350-c00c) stays in the shared machine's line, for what that run cannot show: the search for every element with the default ring, and the corrected check failing without the fix. Waiting on that machine.
- 2026-12-23T10:37Z Second remote job (20261223-100350-c00c, at ec098cdc2): the check holds both ways, and the search works.
  - With the fix, menu-ring passes 10 of 10 (context menu, menu, select, menu bar, a web view's surface; light and dark) and the list checks 50 of 50. Without it, all 10 fail; the surface has a blue ring too (2,868 pixels), seen in its picture.
  - The search, ring forced on in 302 entries. In what ships, two kinds are named so far: a list with nothing selected (T164's open question for the owner), and a menu bar's titles, whose look the app gives.
  - In the prototypes, many buttons with no look for the focus: dock tiles, bar titles, control center tiles, a notification's open button, now playing, the app grid's keys. The canvas's own demo entries have a few.
  - My job cut short its list of rings it could not match to an element, and the menus were on that list. So 'nothing else in the library' is not shown yet. A third, short job (20261223-103739-74e3) prints it whole; waiting on the shared machine.
