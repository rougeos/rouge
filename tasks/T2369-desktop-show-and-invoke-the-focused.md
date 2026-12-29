---
id: T2369
title: Desktop — Show and invoke the focused Files window’s commands in the menu bar
status: in-progress
owner: t741-commands
area: kit
created: 2026-12-28
updated: 2026-12-29T00:40Z
parent: T1709
preview: canvas kit/t2369-bar-menus: Menu bar: the app's menus
---

## Goal

Files publishes File commands with CommandWindow. The desktop bar currently shows the app name alone. See kit/docs/commands.md under “The global menu bar” and the focused app in shell-menubar. T094 covered the command registry. T2300 covers store apps.

The owner, 28 December 2026 in T1709, on the sample menu beside Search

“Yes that's good. But just to be clear: that file menu won't be there.”

Use two Files windows in different folders. New Window should open another visit to the folder in the focused one. Keep the existing keyboard route working when no menu is shown.

## Done when

- [ ] With two Files windows, the desktop shows the focused window’s File menu. New Window matches its shortcut and opens that window’s current folder.
- [ ] Changing focus, closing the window or opening a modal question cannot send a stale command to another browser. Check disabled actions and the keyboard on the installed desktop.

## Log

- 2026-12-28T12:50Z Kit confirmed that T741 will bring the focused window’s commands to the desktop menu using DBusMenu. T2366 covers the toolbar below it. Check both Files windows on the installed desktop when available.
- 2026-12-28T23:19Z assigned: t741-commands
- 2026-12-28T23:23Z started
- 2026-12-28T23:23Z Read T1709's thread and D80. The owner's words there are about a File menu inside the window, beside Search. D80 puts the focused app's menus in the bar at the top of the screen, and the owner chose that in the canvas, with the menus after the app's name
  - So the place is settled; how it looks there gets an entry in the canvas for the owner. It is based on kit/joint-68, after T741's list of shortcuts and T2301's rows
- 2026-12-29T00:01Z First runs on both processors (gh-52409487424 on arm64, gh-52409503371 on x86_64): the menus are in the bar, for a small app and for Files
  - The titles, the keys, a check that changes while its menu is open, two windows, an app that does not answer and one without menus passed on both. A menu is there 75 ms after the press
  - Three checks were red on both, each for what the check did itself: it asked for a window in a way that an open menu holds back, it read a mark that menus do not have, and Files' folder was outside Home
  - Corrected in 9871215d5e, which runs now with the faults: gh-52413231779, gh-52413255120, gh-52413276553
- 2026-12-29T00:07Z preview: canvas kit/t2369-bar-menus: Menu bar: the app's menus
- 2026-12-29T00:40Z Files with two windows, on the hosted desktop of both processors (gh-52415912949 on arm64, gh-52415937426 on x86_64)
  - New Window in the bar's File menu opens the folder of the window in front, whichever it is, as the shortcut does. While Files asks a question it is gray, and with the window closed the menu is the other one's
  - A row chosen as another window comes to the front, or as its window goes, runs nowhere
  - Both outside readings of the change in the menus' reader were received and judged. What they asked for is in 75a2c607f8, and nine faults of it were each seen caught
  - The entry for the owner, 'Menu bar: the app's menus', is named on this task and not asked. It shows Files' menu, an app with eleven menus, and one that does not answer. Two things are left open in it: a place for titles that have no room, and menus that another maker's app fills only as they open
