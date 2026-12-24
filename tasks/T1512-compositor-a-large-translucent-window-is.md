---
id: T1512
title: Compositor: a large translucent window is dragged at the screen's full rate
status: in-progress
owner: t1512-drag-blur
area: kit
created: 2026-12-24
updated: 2026-12-24T23:10Z
---

## Goal

A window dragged on the laptop follows the pointer at the screen's full rate, however large it is.

The owner, on the laptop, 2026-12-24, told to the Mac coordinator: "Not sure if that's related to blur, but dragging a window on [the laptop] feels slow."

It is the blur. While a window is dragged, what is behind it is blurred again for every frame, for the whole of the window, although nothing behind it changes: only the place it is read at does. With a large window on a screen at 2x that takes longer than one refresh, so every second frame is missed.

T1507 makes each of those blurs cheaper. This task makes them unnecessary: a blurred picture of more than the window's own place, made once as the drag begins, from which each frame takes its part.

## Done when

- [ ] Dragging a large translucent window over a desktop where nothing else moves makes one blur for the whole drag, not one a frame: counted, with a check that fails without the change
- [ ] The picture under the window is the same as a blur made for that place, within a bound the check states, at 1x, 1.5x and 2x, on both painters where it applies
- [ ] With something moving behind the dragged window a frame costs no more than today
- [ ] Read on the laptop with a large window: the drag keeps the screen's full rate

## Log

- 2026-12-24T22:50Z assigned: t1512-drag-blur
- 2026-12-24T22:50Z started
- 2026-12-24T22:50Z Handed to a new agent, with the design note first. The idea: what a blur looks like at a point of the screen depends on what is behind it and not on where the window is, so one picture of a wider area serves the whole drag.
- 2026-12-24T22:58Z Design note sent to the coordinator; nothing is built before the answer.
  - The idea holds: the blur's grid fixed to the output, and one wider picture kept while only the window's place changes.
  - In a model of the filter the wide picture and one made for the place differ by at most 1 level of 255 before the saturation. Today the same place differs by 6 and more, by where the window is.
  - Proposed bound: a wide picture costs at most two of today's blurs, up to the whole output.
- 2026-12-24T22:59Z The design is approved by the coordinator.
  - The blur's grid is fixed to the output, so one place has one picture however the window got there. Today it changes a little with each pixel of a drag, a shimmer that goes with this.
  - When only a window's place changes, a wider picture is made once and each frame draws its part of it. It costs at most two of today's blurs and is at most the whole screen: for a window as large as the one the owner dragged it is the whole screen.
  - Where something behind keeps changing, a video for example, everything stays as today.
- 2026-12-24T23:00Z The coordinator approved the note as written: a wide picture costs at most two blurs of the window's own; 100 and 500 ms are named choices; pixman gets the grid only.
  - First piece at bc78bf8a0: while the blur is off, the screen is drawn as usual. Hosted job gh-51682658951 runs.
- 2026-12-24T23:01Z The owner, told to the Mac coordinator on 2026-12-24 at about 23:00Z, on this and T1507: "Let me know when both are live." and "MacOS does it fine, there's no reason we can't achieve the same."
  - So the measure is a drag at the screen's full rate on the laptop. When both are in the laptop's image, the owner is told.
- 2026-12-24T23:07Z A real drag of the owner's window read on the laptop, with a virtual pointer, back and forth for ten seconds: the older build reaches about half of the screen's rate, as the owner felt it. With T1507 it is about three quarters.
  - So T1507 alone is not enough, and this task decides it.
  - Asked for next: the same drag with the blur switched off, which says what is left beside it.
- 2026-12-24T23:09Z The owner's drag read again on the laptop with the blur switched off: practically the screen's full rate, and about 4 of 10 parts of a frame's time gone. So one blur for the whole drag is the right repair; what a drag costs beside the blur fits in a refresh.
  - The same drag by a virtual pointer is kept as a script, for the reading of this piece.
- 2026-12-24T23:10Z Commit bc78bf8a0, to be taken by itself: while the blur is off, the screen is drawn as usual.
  - Job gh-51682658951, both painters: 570 checks passed, 0 failed; 357 unit tests; clippy clean.
  - With the old wait put back, exactly the line "(off, drawn)" is red on both painters.
