---
id: T1627
title: Framework: an app drags a file or a text out of its window
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T12:03Z
---

## Goal

None of our apps can start a drag that leaves its window: a file dragged out of Files reaches no other app. Found while trying drags into X11 apps (T346).

`Draggable` (D233) moves things inside a window. The renderer has the other half, a drag that other programs can take, and the framework does not offer it yet. The compositor already shows what is dragged under the pointer (T1393) and ends a drag at Escape (T1523).

What an app may learn of a drag before it is dropped is the owner's to rule for apps of other makers; it is not settled here.

## Done when

- [ ] A proposal: what an app writes to offer a file, a text or a picture, the picture under the pointer, copy or move, and how a sandboxed app gets to read a file it is given
- [ ] A row dragged out of one of our apps arrives in another app of ours and in a GTK app, seen in a check, with a drag that is let go over nothing and one ended by Escape
- [ ] Files' coordinator is told, with an entry in kit/docs/changes.md
