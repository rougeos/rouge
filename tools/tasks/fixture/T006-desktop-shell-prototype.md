---
id: T006
title: Desktop shell prototype
status: in-progress
owner: shell agent
area: kit
created: 2026-12-11
updated: 2026-12-16T14:05Z
---

## Goal

A prototype of the desktop shell from the component library: a menu bar, windows that stack and move, a dock and a clock. It is made of smaller tasks (T007, T008).

## Done when

- [x] Windows that stack, move and resize.
- [x] The menu bar with the frontmost app's menus.
- [ ] The dock (T007).
- [ ] The clock and the status area (T008).
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-11T09:00Z started
- 2026-12-11T09:40Z read the earlier shell sketches; the dock and the clock are the first two pieces
- 2026-12-11T11:15Z made T007 and T008 for them
- 2026-12-11T14:02Z the desktop background from the theme's surface token
- 2026-12-11T16:30Z a first window placed on the desktop at its own size
- 2026-12-12T09:05Z windows stack in the order they were opened
- 2026-12-12T10:20Z a press on a window brings it forward
- 2026-12-12T13:45Z the menu bar's height measured on macOS: 24 pt
- 2026-12-12T15:10Z the menu bar drawn, empty
- 2026-12-12T17:55Z commit: the shell's frame and the menu bar
- 2026-12-13T09:30Z the app menu from the window that has the focus
- 2026-12-13T11:00Z a second look at the spacing in the menu bar
- 2026-12-13T14:40Z the focus moves with the frontmost window
- 2026-12-13T16:25Z snapshots in light and dark
- 2026-12-14T09:10Z the pictures show the menu bar one point too tall at scale 2; fixed
- 2026-12-14T11:50Z commit: the frontmost window and its menus
- 2026-12-14T15:05Z waiting for T008 before the status area goes in
- 2026-12-15T09:00Z the shell opens in under a second on the build machine
- 2026-12-15T10:35Z a window dragged by its title bar
- 2026-12-15T13:20Z a window resized from its corner
- 2026-12-15T16:00Z commit: moving and resizing
- 2026-12-16T09:15Z the dock's place decided: the bottom edge, centered
- 2026-12-16T11:45Z a check that a window never sits under the menu bar
- 2026-12-16T14:05Z the check passes at scale 1 and 2
