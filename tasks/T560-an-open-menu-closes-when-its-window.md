---
id: T560
title: An open menu closes when its window loses the focus
status: in-progress
owner: resize corners agent
area: kit
created: 2026-12-22
updated: 2026-12-22T18:11Z
---

## Goal

An open menu stays open when the user presses on the desktop beside its window, under our compositor. Found on 2026-12-22 while measuring menus that leave their window (T535): the check of that press fails for today's in-window menu in both runs, and passes for the popup path.

A menu, a popover or a select that is open closes when its window stops being the focused one, whatever took the focus: a press on the desktop, on another window, on a shell piece, or a key that switches window. D63: this is what the classic guidelines do.

It is fixed in the library, for every overlay that closes on an outside press, and does not wait for the popup path.

## Done when

- [ ] The cause is named: whether the window is told it lost the focus and the overlay ignores it, or the compositor does not say so on a press on the desktop
- [ ] A check that fails on main today: a menu open, a press on the desktop, the menu is closed and nothing else was pressed; the same for a popover and a select, and for focus taken by another window
- [ ] Proven at 2 and 4 CPUs; kit/docs/changes.md if an author can see it; landed on a run the coordinator read

## Log

- 2026-12-22T18:11Z The failing step, from the agent that found it: our compositor headless at 1200 by 800, an app with a small window and a menu at its bottom right, on the in-window menu of today. A click on the menu's trigger opens it; a click at 10, 10, on the desktop where no window is; three seconds later the menu is still in the tree.
  - The check is in the overlay surfaces' test script on the branch kit/t535-overlay-surfaces (the step named os.window.desktop).
  - Not known: whether the window lost the keyboard focus on that press. The in-window menu closes on a press outside its own box and on its window losing the focus; on our compositor a press on the desktop may change no focus at all.
- 2026-12-22T18:11Z assigned: resize corners agent
- 2026-12-22T18:11Z started
