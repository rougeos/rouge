---
id: T761
title: Compositor: GTK apps at three quarters of their size, a first trial
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-23T12:50Z
---

## Goal

The owner, 2026-12-23, answering T481: "option 3: The compositor scales GTK apps to three quarters, with their font raised; Yes, I think a mix of font scaling + total window scaling works. That way the perceived font size remains consistent throughout the OS, but the UI controls in these apps are a little smaller than natively and match better with out style."

This is the first of three steps: a trial in our compositor on one GTK 4 app. The per-client scale of the library our compositor is built on covers surfaces, regions, outputs and pointer events; it does not cover window sizes, the placing of menus, the fractional scale, the input method's rectangle and pointer constraints.

The second step is to know which apps are GTK (shared with T755, which needs the same). The third is the raised font (T482), switched on only together with the first two.

## Done when

- [ ] One GTK 4 app at three quarters under our compositor: resizing, its menus' places, pointer, touch, text input and dragging it between scales, each with a check
- [ ] Text sharpness at scales 1, 1.5 and 2 measured and pictured, GTK 3 at scale 1 included, for the owner to see before anything ships
- [ ] What it costs in the compositor, in lines and in frame time, and whether it is ours or a change of the library
- [ ] What happens to Firefox and other browsers, which read GTK's font but should not be shrunk
- [ ] A report with a go or a no, and the next steps placed in the plan

## Log

- 2026-12-23T11:23Z started
- 2026-12-23T11:23Z Started, on kit/t761-gtk-scale from main. First the reading: how the compositor recognizes a client today, how it tells a scale, and every place where a size or a position crosses between it and a window.
- 2026-12-23T11:26Z The design, told to the coordinator before writing it:
  - Not the library's per-client scale: it rounds every surface to whole points, so at scale 2 half of all window sizes would be drawn a pixel off, and soft.
  - Instead a window keeps its own coordinates and our compositor converts at its edge: drawn at the output's scale times 0.75, one for one; sizes, menus and pointer positions converted where they cross. No patch to the library.
  - The trial names its app by a start option, off by default. Who is GTK is T755's rule, shared later; its agent is told what is needed and how scrolling is converted.
  - Found: our compositor offers neither touch nor a text-input protocol today, so those two items can only be described, not checked.
- 2026-12-23T11:34Z The first cut is written and pushed: a window's own points converted at its edge (src/app_scale.rs), and a step of the headless check, app_scaled, at 1, 1.25, 1.5 and 2. Nothing has compiled yet: the build machine's queue is full, so the hosted desktop run is the first build.
- 2026-12-23T11:52Z Waiting on the build machine: the trial's run is sixth in its line (two jobs at a time). The first compile showed one inference error, fixed.
  - The run builds, runs clippy, the check's new step, then real GTK 4, libadwaita and GTK 3 windows at 1, 1.25, 1.5 and 2, and Firefox and Chromium.
  - Added to it: the font raised by the account's stylesheet instead of the portal, which browsers do not read. If GTK looks the same that way, the browsers' question goes away for GTK 4.
- 2026-12-23T12:09Z The first run on the build machine: a real GTK 4 window at three quarters works.
  - GTK 4 and libadwaita at 1, 1.25, 1.5 and 2: every pixel of the window and its open menu is what the toolkit draws by itself at that scale. No softness is added.
  - Presses, the menu's items, typing, resizing by an edge, moving by the bar and a change of the screen's scale work in real GTK 4, libadwaita and GTK 3 windows.
  - Raising GTK's font by the account's stylesheet gives the same picture as raising it through the portal, so the portal could go on saying our own size to everything else.
  - Found and fixed: the software renderer shrank GTK 3 by dropping pixels (its one filter is set for enlarging). The GPU renderer was right.
  - Not yet explained: selecting text by a drag reported nothing, in all three toolkits. The next run has the same steps in a window that is not scaled, to tell the trial's script from the compositor.
  - The new check's step had 12 failures a renderer; those I read were its own rounding, fixed, and the next run is to show it.
  - Waiting: the next run is seventh in the build machine's line.
- 2026-12-23T12:16Z Waiting on the build machine: eighth of eight in its line, two jobs at a time, not moved in ten minutes.
  - What waits on it: the check's new step after its fixes, the seventeen steps beside it, the browsers, and the pictures. The first run's pictures were lost, cut out of its log because it was too long; the next run sends less.
  - Meanwhile: the README's section is on the branch, and the report is being written.
- 2026-12-23T12:19Z The coordinator started the hosted desktop run on the branch at 8c17d511b: it judges the checks. The build machine keeps only what the runner cannot do: browsers, the unscaled control for the selection, and the pictures.
- 2026-12-23T12:28Z The hosted desktop run on 8c17d511b is green, read whole: 3,059 checks pass, none failed, none unjudged, 186 unit tests.
  - The new step (app_scaled) passes on both renderers at 1, 1.25, 1.5 and 2: the scale told, sizes, one for one drawing, pointer, scroll, keys, menus' places, resizing by either edge, maximized, fullscreen and back, a change of scale, an app nobody named. 19 and 21 s.
  - A frame costs the same scaled or not: 3.64 and 3.62 ms on the software renderer, 16.12 and 16.07 ms on OpenGL on the runner's processors (four large windows).
  - Left on the build machine: browsers, the unscaled control for the text selection, the pictures.
- 2026-12-23T12:50Z The trial's second run: browsers, real apps and GTK 3 on the GPU renderer's path. The report is written, but for two results.
  - The selection by a drag fails the same in a window that is not scaled, so scaling is not the cause. A better test of it is queued.
  - Browsers: neither page changes with the raised font; Firefox's and Chromium's own tabs do. Scaled, their pages shrink to three quarters, so they are better not scaled.
  - Raised by GTK's stylesheet instead of the portal, Chromium does not change by one pixel. Firefox still does; a rule that names its window is queued to be tried.
  - GTK 3 at scale 1 and 2 is softer: the edges of its text are a fifth to a quarter less steep. The pictures are made; the owner is to judge.
  - Waiting: the last short run is thirteenth in the build machine's line.
