---
id: T823
title: Design previews: the canvas is current, a reload never blanks it, the record is true
status: queued
owner: no agent yet
area: kit
created: 2026-12-23
updated: 2026-12-23T12:50Z
---

## Goal

Open Preview in the Tasks app always opens the design round as it is.

Three faults seen in December's rounds:

- A round's branch without main's newer canvas opens an older canvas: the owner could not reach the edges of a zoomed page although main had the repair.
- After a hot reload the window can go blank until a file is touched again.
- The preview's record on disk still says open after the window was closed.

## Done when

- [ ] A round that is behind main's canvas is said when it is posted, or the launcher uses main's canvas with the round's entries
- [ ] A hot reload that throws shows the error in the window and draws again at the next save
- [ ] The record follows the window's process
