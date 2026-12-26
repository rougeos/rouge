---
id: T368
title: Tasks app on hardware at scale 2: the list starts scrolled, its first row cut
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-21
updated: 2026-12-23T20:15Z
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
- 2026-12-23T19:42Z 92 starts on kit/base-d3 (3818613bc) show the list at its top: sway, resized as it opens, and our compositor with the scale changed; scale 1 and 2, three painters (gh-51416240199).
  - The commit the machine ran (05105312) builds in a hosted job. The first runs there and on today's code read nothing: a mistake in my script, mended. Started again, with the development strip coming late so that the compositor makes the window smaller after its first layout.
- 2026-12-23T20:12Z Not reproduced. 102 starts on the commit the machine ran (05105312; gh-51424657811) and 142 on today's code (gh-51416240199, gh-51424675046) all show the list at its top: offset 0 in every recorded frame, the first row 3 points under the edge.
  - Tried, at scale 1 and 2: sway with the window resized as it opens; our compositor alone, with the development strip 0, 1.5 and 6 s late, and with a change of scale.
  - The suspected cause does not happen there: on that commit the strip, coming late, leaves the 1100x720 window as it is on a 1280x800 screen. Only sway resized a window after its first layout.
  - Not covered: the machine's own graphics driver, and its slow start. The old commit's test helper has no setting for the GPU painter alone, so 48 more starts there did not run; the painter as shipped did.
  - It is not T307's fault: that rule acts only on a list that follows its end, and this one does not.
- 2026-12-23T20:15Z done

## Result

Not reproduced. The list opened at its top in all 102 starts on the commit the machine ran and in all 142 on today's code, at scale 1 and 2.

Not covered: that machine's own graphics driver and its start of about 5 s. If it is seen there again, that is where to look first.
