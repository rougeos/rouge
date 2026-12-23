---
id: T368
title: Tasks app on hardware at scale 2: the list starts scrolled, its first row cut
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-21
updated: 2026-12-23T19:14Z
---

## Goal

Seen on the first run of the play set on real Apple Silicon hardware (an M1 laptop, 2560 by 1600, scale 2; the Mac coordinator's picture, read by the kit coordinator, 2026-12-21): the Tasks app's middle list starts scrolled. Its first row ("Boot test on the lab machine") is above the top edge and the second is cut by it. After a change of scale to 1.5 the list lays out again and all three rows show from the top.

Not seen in the VM at scale 1 with the same window size in points.

Not known: whether it is the scale (2), or the slow start on that machine (the strip took 5.5 s to its first frame, so the window was fitted to the usable area after its first layout), that brings it out. A list that keeps a wrong offset when its window is resized at start is the likelier cause; T307 (a list at its end loses its end when width and height change) may be the same fault.

## Done when

- [ ] Reproduced without the hardware: under our compositor in the headless check or the VM (scale 2, and a window resized by the compositor right after its first frame), with the list's scroll offset and sizes read from the inspect tree
- [ ] The cause named; a check that fails before the fix
- [ ] Fixed; seen on the hardware by the Mac coordinator at its next image

## Log

- 2026-12-21T23:58Z The Mac coordinator checked: the dev apps' unit on that image does not set the inspect socket, so the tree cannot be read on the hardware. To be reproduced under the headless compositor at scale 2.
- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T19:12Z assigned: t674-canvas-zoom
- 2026-12-23T19:13Z started
- 2026-12-23T19:14Z First answer under way: is it still there on kit/base-d3 (3818613bc)? A hosted job (gh-51416240199) at scale 1 and 2: the Messages thread at its end through nine changes of the window's size, and the Tasks app started under sway and our compositor, resized as it opens and changed in scale.
