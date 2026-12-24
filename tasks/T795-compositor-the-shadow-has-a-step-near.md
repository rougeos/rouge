---
id: T795
title: Compositor: the shadow has a step near each corner at scales between 1 and 2, without a graphics card
status: done
owner: t530-blur
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

On the painter without a graphics card, at 1.25, 1.5 and 1.75, a window's shadow has a visible step near each corner: 8 to 10 levels of 255 where its corner piece meets its edge piece. Seen on our own app's window at 1.5, as darker patches at the corners. Found while the corners were made round there (T563); it was there before.

## Done when

- [x] At 1.25, 1.5 and 1.75 the shadow has no step a person can see where its pieces meet, on both painters; a check reads it and fails on the build of before
- [x] Nothing changes at 1 and 2, and a frame costs no more

## Log

- 2026-12-23T15:30Z started
- 2026-12-23T15:30Z The cause, read in the library and seen in a check: on the cpu painter an edge piece one pixel thick is stretched along the window and blended with the clear outside it, and the corners are resampled to whole points.
  - The change: the pieces are placed by the output's pixels, corners pixel for pixel, edges read inside their ends.
  - The new check (in shadow_reach) fails on the build of before at 1.25, 1.5 and 1.75 on the cpu painter (a step of 18 to 19 of 255) and passes at 1 and 2 and on OpenGL ES.
  - Pushed as d3638eca6 on kit/frame-bounds [skip ci]; its first compile runs on the build machine, then one desktop run.
- 2026-12-23T15:36Z Moved on top of kit/corners-and-dark (aefb5cc30), as the coordinator asked. T622 there places the shadow by the pixel, so my own placing is dropped and only the rest of this task is left.
  - The rest: the shell's painter has one pixel stretched along the window, and it was read whole, so the cpu painter blended it with the clear outside. An edge of fewer than three pixels now has its middle one three times and is read inside its ends.
  - The test painter's design shadow now answers its corners as the shell's painter does; before, the check would not have shown this case on the new base.
  - Pushed as e6246c84a on kit/bounds-and-shadow; desktop run 51370631746 started by hand, its first compile.
- 2026-12-23T15:51Z Desktop run 51370631746 on e6246c84a is green: 3,668 PASS, 0 FAIL, 0 UNJUDGED in the four parts.
  - The shadow check there, 4 pixels out of the window's sides: the largest step is 1 of 255 at 1.25, 1.5, 1.75 and 2 and 2 at scale 1, on both painters; each side is one color between its corners.
  - Still open: the same check on the build of before with the new base, the pictures, and what a frame costs. The first two run in a hosted job (gh-51373887385), the last waits for the build machine.
- 2026-12-23T16:07Z The check on the build of before, on the new base (hosted job gh-51374865250, only the file of the change put back): it fails on the cpu painter at 1.25, 1.5 and 1.75, a step of 25 to 26 of 255, and passes at 1 and 2 and on OpenGL ES. On the build of after it passes everywhere, 1 of 255 at the fractional scales.
  - Pictures of both builds at five scales, compared byte by byte: at 1 and 2 nothing changes on either painter, on OpenGL ES nothing at any scale.
  - I looked at the cpu painter's pictures of before and after at 1.25, 1.5 and 1.75, also with the contrast raised: the gaps in the shadow beside each corner are gone. The shadow over the light window is now the same pixel for pixel on both painters; before they differed by up to 20 of 255.
  - Seen, older than this and not changed: at a fractional scale the outermost pixel of a window whose client draws at a whole scale is darker on the cpu painter (198 for 240 at 1.5), because its stretched buffer is blended with the clear outside it.
  - Still open: what a frame costs. One reading a build shows no clear change; a measurement of both builds in turns waits for the build machine.
- 2026-12-23T16:09Z What a whole frame costs, both builds in turns on the build machine, 6 starts each, medians of 200 frames (before is the base with neither of the branch's two changes):
  - cpu painter: at 2, 0.98 ms before and 0.97 after; at 1, 0.38 and 0.37; at 1.5, 1.87 and 1.94.
  - OpenGL ES in software: at 1.5, 3.26 and 2.98; at 1, 2.38 and 2.36.
  - So nothing at 1 and 2. At 1.5 on the cpu painter it is 0.07 ms more (4 %), and that is not noise: the two spreads do not meet (1.87 to 1.88 before, 1.94 to 2.02 after).
  - Not verified: a real graphics card.
- 2026-12-23T16:09Z checked: At 1.25, 1.5 and 1.75 the shadow has no step a person can see where its pieces meet, on both painters; a check reads it and fails on the build of before
- 2026-12-23T16:32Z On main as fe00de765 (desktop run 51379482107 read whole: 3,709 PASS, no FAIL). At 1 and 2 the pictures are the same as before. A frame costs 0.07 ms more at 1.5 on the CPU painter, accepted by the coordinator.
- 2026-12-23T16:32Z checked: Nothing changes at 1 and 2, and a frame costs no more
- 2026-12-23T16:32Z done

## Result

The shadow meets the corners with no step at scales between 1 and 2. On main as fe00de765.
