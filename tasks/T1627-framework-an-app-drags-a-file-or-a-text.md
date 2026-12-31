---
id: T1627
title: Framework: an app drags a file or a text out of its window
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-30T05:33Z
---

## Goal

None of our apps can start a drag that leaves its window: a file dragged out of Files reaches no other app. Found while trying drags into X11 apps (T346).

`Draggable` (D233) moves things inside a window. The renderer has the other half, a drag that other programs can take, and the framework does not offer it yet. The compositor already shows what is dragged under the pointer (T1393) and ends a drag at Escape (T1523).

What an app may learn of a drag before it is dropped is the owner's to rule for apps of other makers; it is not settled here.

## Done when

- [x] A proposal: what an app writes to offer a file, a text or a picture, the picture under the pointer, copy or move, and how a sandboxed app gets to read a file it is given
- [x] A row dragged out of one of our apps arrives in another app of ours and in a GTK app, seen in a check, with a drag that is let go over nothing and one ended by Escape
- [x] Files' coordinator is told, with an entry in kit/docs/changes.md

## Log

- 2026-12-29T02:50Z assigned: t2060-lists
- 2026-12-29T02:50Z started
- 2026-12-29T02:52Z Proposal on kit/t1627-drag-out, kit/docs/proposals/drag-out.md; sent to the coordinator. The renderer already has both sides; the framework offers neither.
- 2026-12-29T02:56Z First form written on kit/t1627-drag-out (ce8959c4c8): offer on elements and List items, takes + onDrop, a drag-out check (kit and GTK 4 targets, Escape, let go over nothing). Hosted run gh-52436992987 going.
- 2026-12-29T04:17Z checked: A proposal: what an app writes to offer a file, a text or a picture, the picture under the pointer, copy or move, and how a sandboxed app gets to read a file it is given
- 2026-12-29T04:17Z checked: A row dragged out of one of our apps arrives in another app of ours and in a GTK app, seen in a check, with a drag that is let go over nothing and one ended by Escape
- 2026-12-29T04:17Z checked: Files' coordinator is told, with an entry in kit/docs/changes.md
- 2026-12-29T04:17Z First form proven (hosted arm64 gh-52438403760, dd21469e35): drag-out 5/0 (our app, GTK 4, Escape, let go over nothing), lists 115/0, row-menu 44/0, table-rows 35/0, unavailable 6/0, kit-core, types and react tests 244/0; four faults each seen red. Not run: sidebar-rows (the job named it wrongly), x86_64, macOS. Ready for the 70th; not on a joint branch yet. Next: the stale-offer check (proposal's last section) and reading a given file from a sandbox.
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T05:22Z In the desktop's 70th build. Tried together with the renderer's next version: green (gh-52452247384).
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-30T05:33Z done

## Result

A person can drag a file, a text or a link out of a window of an app built on the framework. On main with the 70th build (02e8b32763).
