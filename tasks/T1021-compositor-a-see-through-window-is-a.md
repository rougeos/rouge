---
id: T1021
title: Compositor: a see-through window is a little darker in its round corners
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

A see-through window with round corners is 6 to 8 of 255 darker in its corners than in its body, on both renderers. It was seen while T796 was checked.

First the cause, in one paragraph: perhaps the window's own shadow shows through. Then the repair, if it is small.

## Done when

- [x] The cause is written down, shown by a picture's values
- [x] The corners are as light as the body, or the reason they are not is accepted by the coordinator

## Log

- 2026-12-23T20:22Z started: The cause: the stand-in shadow is drawn under the window too. The repair is written while T574's trial runs.
- 2026-12-23T20:22Z The cause: with no painter, a window's shadow is made in code, and that picture had its full darkness (28% at the edge) under the window too. Its middle is never drawn, so a band along the window's four edges was left, as wide as the corners' curves, and a see-through window showed it.
  - By numbers: 28% black over the check's background, seen through 50% white, is (143, 144, 149); the check read (143, 144, 149) on OpenGL ES and (142, 144, 149) on pixman, against (148, 151, 157) in the body.
  - The repair: the picture is clear where the window covers the whole pixel. Pixels it covers in part, on a curve, keep their shadow, so an opaque window looks the same.
  - Commit 0ea82ae09 on kit/t1021-shadow-under-window, with a unit test and a check by picture at 1, 1.5 and 2. Running with and without the repair: gh-51429730116.
  - Not looked at yet: the painter's own shadow. T490 is the renderer's side of the same.
- 2026-12-23T20:30Z checked: The cause is written down, shown by a picture's values
- 2026-12-23T20:30Z checked: The corners are as light as the body, or the reason they are not is accepted by the coordinator
- 2026-12-23T20:30Z Proved on one hosted run, arm64, both renderers (gh-51429730116). With the repair a see-through window with no painter reads (148, 151, 157) at its four sides and four corners, as in its body, at 1, 1.5 and 2; 279 unit tests and six neighbouring steps pass. Without it the unit test and all six new lines fail, every point at (142 to 143, 144, 149).
  - Handed over: kit/t1021-shadow-under-window, 0ea82ae09.
  - Not run: the whole headless check, x86_64, a real graphics card. The painter's own shadow is T490's.
- 2026-12-23T21:59Z The fifth tree's desktop run 51443101524 (arm64): this task's 6 lines pass, none unjudged.
- 2026-12-23T22:44Z done

## Result

On main in c101fa71a; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
