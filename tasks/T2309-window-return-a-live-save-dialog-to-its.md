---
id: T2309
title: Window — Return a live Save dialog to its compact size
status: in-progress
owner: t2309-dialog-size
area: kit
created: 2026-12-28
updated: 2026-12-28T06:40Z
parent: T659
---

## Goal

Files T659 needs to move between Simple Save and Browse in the same modal window. The owner approved the layout in iteration 7.

Start a Window at 440 × 175 pt. Raise its minimum for Browse, then lower it and request 440 × 175 pt again. Today initialSize is read only on first show, and lowering minSize leaves the large window in place.

How should Files ask for that change while preserving the caller, its modal relationship and the current request? A name error needs another 22 pt. The replacement question also needs room.

## Done when

- [ ] Files has a documented way to grow and shrink an already open dialog without closing it or recording the change as a manual resize.
- [ ] Try compact, full, compact and a validation error in one parented request. Check focus and the available screen bounds.

## Log

- 2026-12-28T06:25Z assigned: t2309-dialog-size
- 2026-12-28T06:25Z started
- 2026-12-28T06:26Z Piece 1: Quick Look takes no onOpen as 'no Open button' (kit/t2309-dialog-size). Node test 25 pass; with Open always drawn the new one fails. Types pass.
- 2026-12-28T06:40Z Step 1 (numbers, and the dialog's place in our compositor) written and pushed to kit/t2309-dialog-size. Not built yet: a hosted job next.
