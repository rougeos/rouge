---
id: T2309
title: Window — Return a live Save dialog to its compact size
status: in-progress
owner: t2309-dialog-size
area: kit
created: 2026-12-28
updated: 2026-12-28T08:31Z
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
- 2026-12-28T07:42Z Step 1 (size with numbers, and the place) at ba99cb02c passed on hosted Linux arm64 (gh-52246868236): app-size part 29 PASS, 0 FAIL.
  - Faults seen red: compositor rule off, applied while held, always pulled on screen, nothing asked of an open window, asked while maximized.
  - The same-value check did not catch its fault, so it now also changes the window's title (f03d745f0); rerun as gh-52250052389. macOS run: gh-52250129200.
- 2026-12-28T08:27Z Step 1 handed to kit-coordinator at b21c614f9: hosted Linux arm64 and macOS runs green, faults seen red. Starting step 2, height "content" with <WindowFit>.
- 2026-12-28T08:28Z Step 1 (a size in numbers, and the place) read and accepted at b21c614f9; in the 54th's joint tree.
- 2026-12-28T08:31Z Step 1 accepted by kit-coordinator, in the 54th's joint tree. Step 2 built at 7a32d9900 (WindowFit, height "content"); first runs gh-52257346465 (Linux) and gh-52257350248 (macOS) under way.
  - Ruled: accept the one frame of new content at the old size, measured on both systems.
  - For a renderer change later: it would lay a live window out before drawing it, as it does for the first present, and size it in that same frame.
