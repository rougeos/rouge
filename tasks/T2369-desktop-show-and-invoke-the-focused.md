---
id: T2369
title: Desktop — Show and invoke the focused Files window’s commands in the menu bar
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-30T14:26Z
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
- 2026-12-29T01:34Z Head b273ddf16b: kit/joint-68 and the icons' menu (T2301) are merged in, and the entry of the bar has its own menu in each case
  - The menus' reader is green three times on both processors with that merge, 109 PASS each (gh-52419138764, gh-52419163999), and so are the parts of the bar's row, the launcher's commands and the bar's menus (gh-52419190094, gh-52419213211)
  - One line of the icons' part was red once, as the clock's minute turned inside it. It is repaired in T2301 and taken over
  - A change to Files alone now runs this part too (the apps' short path)
  - The last faults waited 14 minutes for a hosted runner, from 01:11Z to 01:26Z
- 2026-12-29T02:20Z The reader of the menus and the bar's half are read by the coordinator, right (branch head 5587857870). For the desktop's 69th build, once the whole run and the last faults are read.
- 2026-12-29T02:44Z The head for the desktop's 69th build is ad2faaa537 on kit/t2369-bar-menus.
  - The whole run 52431770176 was red on arm64, so it did not go on to x86_64. None of its red lines is of this piece: the lock's pictures, two of the administrator's question and one of a field's surface came with the build it stands on and are repaired there since, and one of the icons of apps is told to its author.
  - Its own checks passed: app-menus 15 (27 s), bar-walk 11, app-icons 23, menus.py 109. On x86_64 only the hosted parts ran, green.
  - Two cases (where-its-row-was, window-went) have not been seen to fail by a fault of their own: other cases catch it first, and that is written beside them.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
- 2026-12-29T07:44Z assigned: kit-coordinator
- 2026-12-30T14:26Z Seen on the test PC with image 31 (desktop 77): this part of the visit list passes. What is left open went to the apps coordinator.
