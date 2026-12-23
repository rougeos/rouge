---
id: T832
title: Compositor: the window's soft shadow at the design's full strength
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-23T15:33Z
---

## Goal

The soft shadow our compositor draws under a window is weaker than the one the owner settled in the canvas (T155).

The shadow's picture is cast by a small box and stretched to the window's size, so it loses strength. By a model, the selected window had about half of the design's strength under its lower edge; T622's corner fix brings it to about 70%.

The real desktop should show what the canvas shows, light and dark, at every scale.

## Done when

- [ ] Measured on pictures: the strength beside and under a window, ours against the design's values, for the selected and the other windows, light and dark
- [ ] The two agree within a stated bound, and a check holds it
- [ ] The cost of a frame is measured before and after

## Log

- 2026-12-23T15:01Z A model of where the strength goes, before any code (numbers computed, not yet measured on pictures)
  - only the window with focus loses strength: its shadow is blurred so widely that the small box that casts our picture is not wide enough for it. Under the lower edge we draw 68% of the design's, beside the window 57%, over the top edge 75%; the other windows' shadow is within 3%
  - the repair is small: ask the painter for a larger picture, with 60 points of the window inside each corner instead of 23. The largest difference from the design is then under 2 of 255, in light and dark
  - the picture grows from 329 to 477 pixels a side at scale 2 (0.41 to 0.87 MiB), inside today's bound of 512; above scale 2.1 it would not fit whole, and takes what fits
  - to do after T812: the change, the measurement on pictures, a check, and a frame's cost before and after
- 2026-12-23T15:08Z started
- 2026-12-23T15:09Z The change is written on top of T812, not yet compiled or run: the active window's picture holds 60 points of the window inside each corner, in the same bound of 512 pixels.
  - A window under 120 points high or wide keeps the smaller picture: two larger corners would be cut where they meet, and the shadow would show a step there.
  - A check in the framework's painter part reads the shadow beside, under and over a window and compares it with the design's numbers, light and dark. A unit test holds the picture's size at every scale.
  - Next: T812's runs first, then one run of each workflow on this.
- 2026-12-23T15:16Z The coordinator: this changes what the owner sees at every window, so it is measured, before and after pictures are made, and it goes to the owner as a question with the pictures. It does not land before their answer.
- 2026-12-23T15:20Z A job that measures it is ready for the build machine: two compositors, before and after, with the desktop's own painter; the selected window's shadow read beside, under and over it at scales 1, 1.75 and 2, light and dark, against the design's numbers; what a whole frame costs; and the pictures for the owner.
  - It starts when my one place there is free.
- 2026-12-23T15:33Z Moved onto the joint branch of the three compositor pieces (kit/corners-and-dark), which it waits behind. Its measuring job compares with that branch's head.
