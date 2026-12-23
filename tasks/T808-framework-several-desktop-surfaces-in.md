---
id: T808
title: Framework: several desktop surfaces in one program
status: queued
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T12:24Z
---

## Goal

The owner, 2026-12-23, on T323: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)" (D236).

Today a process shows one desktop surface: a second <ShellSurface> is warned of and not shown. One program for the bar, the dock, the notifications, the overlays and the launcher needs several at once, each with its own place, size, layer and screen.

What must hold: a script error in one surface leaves the others standing, a surface that is not shown costs next to nothing, and the menus and keyboard focus of each work as they do today.

## Done when

- [ ] Two and five surfaces in one process, opened and closed at run time, each with its own layer, size and input, checked under our compositor
- [ ] An error thrown in one surface's tree takes down that surface only, and it comes back
- [ ] The memory of one, two, three and five surfaces in one process measured beside one process each, on the software path and, by the base system's coordinator, on the test PC's GPU
- [ ] kit/docs/shell-surfaces.md says it, and changes.md has its entry
