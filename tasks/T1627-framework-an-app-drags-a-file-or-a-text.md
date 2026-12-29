---
id: T1627
title: Framework: an app drags a file or a text out of its window
status: in-progress
owner: t2060-lists
area: kit
created: 2026-12-26
updated: 2026-12-29T02:56Z
---

## Goal

None of our apps can start a drag that leaves its window: a file dragged out of Files reaches no other app. Found while trying drags into X11 apps (T346).

`Draggable` (D233) moves things inside a window. The renderer has the other half, a drag that other programs can take, and the framework does not offer it yet. The compositor already shows what is dragged under the pointer (T1393) and ends a drag at Escape (T1523).

What an app may learn of a drag before it is dropped is the owner's to rule for apps of other makers; it is not settled here.

## Done when

- [ ] A proposal: what an app writes to offer a file, a text or a picture, the picture under the pointer, copy or move, and how a sandboxed app gets to read a file it is given
- [ ] A row dragged out of one of our apps arrives in another app of ours and in a GTK app, seen in a check, with a drag that is let go over nothing and one ended by Escape
- [ ] Files' coordinator is told, with an entry in kit/docs/changes.md

## Log

- 2026-12-29T02:50Z assigned: t2060-lists
- 2026-12-29T02:50Z started
- 2026-12-29T02:52Z Proposal on kit/t1627-drag-out, kit/docs/proposals/drag-out.md; sent to the coordinator. The renderer already has both sides; the framework offers neither.
- 2026-12-29T02:56Z First form written on kit/t1627-drag-out (ce8959c4c8): offer on elements and List items, takes + onDrop, a drag-out check (kit and GTK 4 targets, Escape, let go over nothing). Hosted run gh-52436992987 going.
