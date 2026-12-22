---
id: T560
title: An open menu closes when its window loses the focus
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T18:10Z
---

## Goal

An open menu stays open when the user presses on the desktop beside its window, under our compositor. Found on 2026-12-22 while measuring menus that leave their window (T535): the check of that press fails for today's in-window menu in both runs, and passes for the popup path.

A menu, a popover or a select that is open closes when its window stops being the focused one, whatever took the focus: a press on the desktop, on another window, on a shell piece, or a key that switches window. D63: this is what the classic guidelines do.

It is fixed in the library, for every overlay that closes on an outside press, and does not wait for the popup path.

## Done when

- [ ] The cause is named: whether the window is told it lost the focus and the overlay ignores it, or the compositor does not say so on a press on the desktop
- [ ] A check that fails on main today: a menu open, a press on the desktop, the menu is closed and nothing else was pressed; the same for a popover and a select, and for focus taken by another window
- [ ] Proven at 2 and 4 CPUs; kit/docs/changes.md if an author can see it; landed on a run the coordinator read
