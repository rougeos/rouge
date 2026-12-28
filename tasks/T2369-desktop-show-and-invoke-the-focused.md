---
id: T2369
title: Desktop — Show and invoke the focused Files window’s commands in the menu bar
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T12:50Z
parent: T1709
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
