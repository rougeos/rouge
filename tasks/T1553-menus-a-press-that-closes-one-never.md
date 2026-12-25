---
id: T1553
title: Menus: a press that closes one never reaches the control under it, even in a slow app
status: in-progress
owner: t1543-long-menus
area: kit
created: 2026-12-25
updated: 2026-12-25T14:37Z
parent: T535
---

## Goal

An open menu takes the next press beside it: the press closes the menu and does nothing else. In a slow app that can go wrong. The menu closes, and the button that was under it is pressed too.

Found with T1543 by a trace (hosted job gh-51792390746). The framework keeps a press back while the app still has an event to answer. The menu is closed at once, by another way. When the press is let through, the menu is gone and so is what caught presses beside it.

T1543 repairs its own part: its menus sent the app an event as they opened, which no longer happens. The general case stays. Any event that is still unanswered at that moment is enough, for example in a list that was just scrolled.

It was seen with menus in a surface of their own, which are off by default for windows. The menus of the menu bar are always of that kind. Whether a menu inside its window has it too is not known yet.

Menus cannot leave their window by default (T535) before this is repaired.

## Done when

- [ ] Shown first, on main: with an app that takes 200 ms to answer an event, a press beside an open menu and what it reaches; with the menu in its window, in a surface of its own, and from the menu bar
- [ ] A press that closes a menu, a select's list or another modal popup reaches no control of the window, however long the app takes
- [ ] A press made after the menu has closed is not lost
- [ ] The check is red on the code before the repair, and the whole kit run is read

## Log

- 2026-12-25T14:35Z assigned: t1543-long-menus
- 2026-12-25T14:35Z Handed to the agent of T1543, whose menus make it likelier. The coordinator's rule: a press is judged as it arrives. If a menu has the window at that moment, the press and its release are the menu's, whatever is on screen when the held input goes on. First it is shown on main, with a slow app, in the three places.
- 2026-12-25T14:35Z started
- 2026-12-25T14:37Z Step 1: check test/slow_press.py (6a2e03474) run on origin/main and on the branch, in window, own surface and shell bar: gh-51800890157.
