---
id: T2842
title: Scrolling: what a program brings into view comes with movement
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T09:16Z
parent: T102
---

## Goal

The owner, 2026-12-31, on T102: "Let's make sure the sidebar animates when moving to an out of view thumbnail (let's make it a standard feature of scrollviews to bring an item into view animated when done programmatically. When after a click, it should remain instant)."

An example: in a PDF, scrolling through the pages moves the marked page in the strip of thumbnails. When that thumbnail is out of view, the strip slides to it instead of jumping.

The coordinator's reading, to be told to the owner: the arrow keys stay instant too, since a held key would otherwise run ahead of the picture.

## Done when

- [ ] An item that a program brings into view (a list, a table, a sidebar, a grid, the strip of thumbnails, a scroll area) comes with movement, with nothing for an app to write
- [x] After a press on an item, the view goes there at once, as today
- [x] With reduced motion it is at once, and a person who scrolls or presses meanwhile takes over
- [x] Checks on both processors, red without the change; scrolling.md and a change note say when it moves and when not

## Log

- 2026-12-31T05:33Z started: Started on the 84th build.
- 2026-12-31T05:41Z First build pushed to kit/t2842-reveal-moves: reveals glide on the pin for up-and-down areas; sideways areas need a renderer patch, written under kit/patches/rune/proposed/. Building and checking on hosted jobs next.
- 2026-12-31T07:00Z Hosted: the new reveal-moves checks pass on arm64 and x86_64 (scroll-into-view part), 15 fail without the change; typecheck, unit tests and the lists, tables, menus, Quick Look and caret parts pass on arm64. Sideways strips only jump until the proposed renderer patch. Checking long menus and the patched build.
- 2026-12-31T07:12Z checked: After a press on an item, the view goes there at once, as today
- 2026-12-31T07:12Z checked: With reduced motion it is at once, and a person who scrolls or presses meanwhile takes over
- 2026-12-31T07:12Z checked: Checks on both processors, red without the change; scrolling.md and a change note say when it moves and when not
- 2026-12-31T07:12Z Head 641174aece on kit/t2842-reveal-moves. reveal-moves checks pass on arm64 and x86_64; long menus pass with the compositor built there; with the proposed renderer patch the sideways check passes too. Item 1 left unchecked: sideways strips only jump until that patch is taken into the pin.
- 2026-12-31T07:35Z Press takeover: the renderer stops only the nearest area of the key given, so an outer area carried by a reveal kept moving; fixed. New check reveal-moves.nest.pointer passes on arm64 and x86_64 and fails without the fix. Head 42435a112a.
- 2026-12-31T07:36Z In the 85th build. A press stops the movement in every area around the target, also a strip inside a page that scrolls: that case was open and is repaired, red without it, green on both processors. Sideways strips still jump, which needs a change in the renderer.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
