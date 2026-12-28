---
id: T2309
title: Window — Return a live Save dialog to its compact size
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T06:20Z
parent: T659
---

## Goal

Files T659 needs to move between Simple Save and Browse in the same modal window. The owner approved the layout in iteration 7.

Start a Window at 440 × 175 pt. Raise its minimum for Browse, then lower it and request 440 × 175 pt again. Today initialSize is read only on first show, and lowering minSize leaves the large window in place.

How should Files ask for that change while preserving the caller, its modal relationship and the current request? A name error needs another 22 pt. The replacement question also needs room.

## Done when

- [ ] Files has a documented way to grow and shrink an already open dialog without closing it or recording the change as a manual resize.
- [ ] Try compact, full, compact and a validation error in one parented request. Check focus and the available screen bounds.
