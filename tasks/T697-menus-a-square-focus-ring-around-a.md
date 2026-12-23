---
id: T697
title: Menus: a square focus ring around a context menu after a key press
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T09:05Z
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
