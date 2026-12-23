---
id: T761
title: Compositor: GTK apps at three quarters of their size, a first trial
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-23T11:34Z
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
