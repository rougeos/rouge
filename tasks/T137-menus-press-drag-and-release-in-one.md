---
id: T137
title: Menus: press, drag and release in one gesture
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T06:00Z
parent: T125
---

## Goal

On a Mac a menu can be used in one gesture: press a title in the menu bar, drag into the menu with the button held, and release on an item to choose it (the same for a pop-up button and a context menu opened by a held press). Ours does nothing while the button is held: a press acts on release, and the held press stays with the title, which the modal menu then covers. Found while building menu-bar switching (T125); it did not work before either. It needs a change in the core (a press that opens an overlay hands the held pointer to it), so it is its own piece of work. Behaviour follows the classic macOS guidelines (D63).

## Done when

- [ ] Press on a menu-bar title, drag, release on an item: the item is chosen; release outside: the menu closes (or stays open after a quick click, as on a Mac: the rule written down and checked)
- [ ] The same for a select and for a menu button
- [ ] A check for each in the behaviour suite; the existing menu checks unchanged
- [ ] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T04:26Z assigned: kit coordinator
- 2026-12-18T06:00Z started
