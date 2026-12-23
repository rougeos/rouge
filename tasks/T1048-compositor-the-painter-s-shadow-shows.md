---
id: T1048
title: Compositor: the painter's shadow shows through a see-through window
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

The desktop painter's shadow piece is cast by a box with no fill, so it is painted under the window too. The compositor draws a band of it under the window's four edges, as wide as its corners' curves. A see-through window shows that band: it is darker there than in its body.

It is what T1021 repaired for the shadow made in code, where there is no painter. T490 found it in the painter's piece, while reading why a box's shadow shows through its own fill.

The repair is the compositor's: it clears the piece where the window covers the whole pixel, and keeps it on the pixels that a corner's curve crosses. The piece stays as it is, because the renderer's own cut would lighten those pixels on opaque windows (T490).

## Done when

- [x] A see-through window is as light at its sides and corners as in its body, with the desktop painter's own shadow, light and dark, on both renderers
- [x] An opaque window looks the same as before, pixel by pixel
- [x] A check fails without the repair

## Log

- 2026-12-23T21:08Z The repair is written: commit 5e5bfe5f4 on kit/painter-shadow-under, from the fifth tree. The painter's piece is cleared as it is cut for a window, with the same measure as the shadow made in code.
  - A unit test: what is under the window is cleared, and every other pixel is as it was painted, also at a radius between two pixels.
  - A check by picture, at 1, 1.5 and 2: the check's own painter can now paint its shadow under the window too, as the desktop's does. Until now it left that clear, so no check could see this.
  - Running, with and without the repair: gh-51438554244. It also runs the desktop's real painter, light and dark, and compares an opaque window's pictures from both builds.
- 2026-12-23T21:26Z checked: A see-through window is as light at its sides and corners as in its body, with the desktop painter's own shadow, light and dark, on both renderers
- 2026-12-23T21:26Z checked: An opaque window looks the same as before, pixel by pixel
- 2026-12-23T21:26Z checked: A check fails without the repair
- 2026-12-23T21:26Z Proved on one hosted run, arm64, both renderers (gh-51438554244).
  - With the repair: 285 unit tests, clippy and ten steps in each renderer, 0 FAIL. Without it, the new unit test and exactly the six new lines fail.
  - The desktop's real painter at 1, 1.5 and 2: a half see-through window is 0 off its body at its sides and corners with the repair; without it, up to 4 of 255 darker in light and 7 in dark.
  - An opaque window of radius 12: 0 pixels differ between the two builds, in all twelve cases.
  - Handed over: kit/painter-shadow-under, 5e5bfe5f4.
  - Not run: the whole headless check, x86_64, a real graphics card.
- 2026-12-23T21:44Z T1059 measured what the clearing costs, on a hosted arm64 runner: 0.07 ms a window at radius 12 and 1x, 0.29 at 12 and 2x, 0.66 at 18 and 2x, 2.05 at 32 and 2x, against 0.03 to 0.28 ms for the cut that was there before.
  - It is paid when a window's shadow picture changes (active, inactive, a new scale), not in every frame.
  - Left as it is: T1061 measures a large see-through window's first frame, and if the clearing shows there it is taken then (only the corners computed, the cut kept once a picture).
- 2026-12-23T21:59Z The fifth tree's desktop run 51443101524 (arm64): this task's 6 lines pass, none unjudged.
- 2026-12-23T22:44Z done

## Result

On main in 4065bfe90; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
