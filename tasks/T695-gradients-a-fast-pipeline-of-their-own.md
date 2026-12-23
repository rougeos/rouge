---
id: T695
title: Gradients: a fast pipeline of their own in the renderer
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T15:06Z
---

## Goal

A gradient's pixel costs over twice a flat color's on the graphics chip: flat fills have a fast pipeline of their own in the renderer, and gradients go through the general one.

Measured on T684, 2026-12-23: 2.9 ms against 1.3 ms for a full screen of 2880 by 1800. T684 makes gradients of three and more stops cost what two stops cost; this would make all of them cheaper.

It touches about ten files of our fork of the renderer, and each move to a newer upstream carries it. So it waits until something needs it.

## Done when

- [ ] What needs it is named, with its milliseconds, before any code
- [ ] Gradients draw through a pipeline of their own, every still equal byte for byte
- [ ] The gain is measured the way T684 did

## Log

- 2026-12-23T15:06Z What needs it, searched in every app and shell piece on main: one thing could, the lock screen's veil. Nothing else draws a large gradient in each frame.
  - The veil is black at the top and bottom, clear in the middle, over the whole screen. It is drawn again in each frame while the background behind it moves.
  - Its cost was 4.4 ms at 2880 by 1800 before T684, on the development Mac. After T684 it should cost what two stops cost, 2.9 ms. That is expected, not measured: the timings wait for a quiet Mac.
  - So a pipeline of its own could save about 1.6 ms a frame there at most (2.9 against 1.3 for a flat color).
  - A cheaper way exists for that one case: the gold and the dust are drawn by our own GPU code, which can darken its own pixels and needs no veil on top. That is for the lock screen's task (T310), and no change of the renderer.
  - The rest: the desktop's background draws its gradient once, only when it has no picture. The soft edges of lists and scrolling areas are a clip, not a gradient. The others are in prototypes, the demo and canvas entries.
  - Proposed: leave this task waiting.
