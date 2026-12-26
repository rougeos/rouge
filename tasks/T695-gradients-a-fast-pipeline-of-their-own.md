---
id: T695
title: Gradients: a fast pipeline of their own in the renderer
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T16:09Z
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
- 2026-12-23T16:09Z Corrected: the gain for the lock screen's veil is not "about 1.6 ms a frame at most", as the entry above says. T684's timings, now taken, put it between 0.9 and 2.7 ms.
  - The veil went from 4.7 to 4.1 ms alone, and now costs what two stops cost, as expected.
  - What two stops cost above a flat color is the most a pipeline of its own could save: 1.6 ms last night and 2.7 tonight for one layer, 0.9 for each of six layers. The figure for one layer changed from night to night with the same renderer.
  - Still proposed: leave this task waiting. The reason is now the cheaper way for the veil (its background's own GPU code darkens its own pixels), not that the gain is small.
- 2026-12-23T16:09Z From the lock screen's agent (T310): the gold background already draws the veil in its own GPU code. The interface's veil is left only over the other backgrounds: a wallpaper, the dust, the bands and the dunes.
  - So less needs this task than the entries above say: only the moving ones of those (dust, bands, dunes), and they can do what the gold does.
