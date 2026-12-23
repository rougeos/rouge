---
id: T809
title: Desktop: its parts in one program, the menu bar first
status: queued
owner: t430-menubar
area: kit
created: 2026-12-23
updated: 2026-12-23T12:24Z
---

## Goal

The owner, 2026-12-23, on T323: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)" (D236).

One program holds the desktop's parts: the menu bar first, then the overlays, the notifications, the dock and the launcher as each is built. Each part keeps its own folder and its own entries in the canvas; only the program that starts them is one.

It is one unit of the session. If it crashes, the session starts it again and windows are untouched (D86).

## Done when

- [ ] The menu bar runs from the desktop's one program, with a place where the next part is added in one line
- [ ] Killed while windows are open, it is back in under a second and the windows did not move; checked
- [ ] The image starts that one unit; agreed with the base system's coordinator
- [ ] The session's memory measured before and after on the test PC
