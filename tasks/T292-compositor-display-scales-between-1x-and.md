---
id: T292
title: Compositor: display scales between 1x and 2x, exact and drawn-at-2-and-shrunk, with a switch
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T06:14Z
---

## Goal

The owner, 2026-12-21 (T268): "we'll also do a test with a full 2x scale that we scale down. I haven't fully decided. Avoiding this kind of pixels is also why there are benefits to that approach."

So the compositor offers both ways of reaching a scale between 1 and 2, with a switch to compare them on a real screen:

- exact: an app that can draw at any scale draws at the exact scale and is shown one for one (D205's trial);
- the macOS way: every app is told 2, and the screen's picture is shrunk.

It also offers the scales of D208 (steps of 25 percent nudged so the screen divides into whole points), picks the default from the screen's density, and rounds positions consistently.

Placed after fullscreen and window frames in the desktop's plan; it needs a real screen between 1x and 2x to judge.

## Done when

- [ ] The compositor runs at 1.25, 1.5 and 1.75 in both ways, switched without a restart
- [ ] Checks: a window's pixels one for one in the exact way; no gap or blur between neighbors at 1.5
- [ ] The owner has compared both on a real screen

## Log

- 2026-12-21T04:12Z assigned: coordinator
- 2026-12-21T05:23Z started
- 2026-12-21T05:23Z assigned: display scale agent
- 2026-12-21T05:50Z Stage 1 under way on kit/t292-scale (from main at 54089050).
  - Found: --scale already existed, but no surface was ever told its scale: wl_compositor was offered at version 5 (no preferred_buffer_scale), the fractional scale was sent once, the headless damage tracker kept the start scale, and nothing could change the scale at run time.
  - Written: src/scale.rs (the default from the panel's density, D208, scale 1 when the size is missing or absurd; set_scale at run time), --scale auto, --physical-size WxH, --internal, control requests scale and set_scale, wl_compositor v6, the upscale filter (nearest at whole scales, linear otherwise).
  - Checks: a new step, scales, in test/headless-check.py, with new probe modes (whole, fractional, pattern, scale-told, redraw, layer-size) and the test painter's --line. All pass on the remote build machine for both renderers; next, the same checks against the compositor at 54089050.
- 2026-12-21T05:58Z Stage 1 checks against the compositor at main's 54089050 (new probe and painter, old src), remote build machine: 36 of the step's checks fail there (both renderers).
  - Fail at head: the scale and set_scale requests; the default from the density; a client told its preferred buffer scale (none was ever sent) and its buffer shown one for one; a client drawing at 1 enlarged as sharp 2x2 blocks (pixman blurred it; GLES already sharp); the frame's 1 pt line as 2 pixels (pixman blurred it; GLES passed); every live-change check.
  - Already passed at head (kept as coverage): a fractional-scale client one for one at a start scale of 2, the pointer at 2, a layer configured in points at 2, the fresh starts.
  - With the change: all pass, both renderers. Added after: what a client may send about scale (undivided buffer, buffer scale 0 or below, viewport 2e9, empty, negative), through changes to 0.25 and 8: the compositor stays up.
  - Pushed as 1def0bfb; the desktop workflow run is 50739138876.
- 2026-12-21T06:08Z The remote build machine cannot be reached since about 06:06 (twice); stage 2's checks wait for the stage-1 workflow run (50739138876, its headless check in progress) to end, then go to the workflow.
- 2026-12-21T06:13Z Stage 1 green on the desktop workflow: run 50739138876 at 1def0bfb (build, unit tests, clippy, the whole headless check, both renderers).
  - Stage 2 pushed as f3cd496f (the two ways, the switch, nudging, checks scale_ways and scale_cost); its run is 50741184335.
- 2026-12-21T06:14Z Stage 1 reported green by the agent (1def0bfb, desktop run 50739138876): a scale per output chosen from the panel's density (whole steps for now: a 13 inch 2560x1600 panel gets 2), --scale and --physical-size, and scale and set_scale on the control socket; a live change re-lays out with pictures equal to a fresh start's.
  - Found and fixed: no surface was ever told its scale (wl_compositor was offered at version 5); the headless damage tracker kept the start scale.
  - 36 of the new step's checks fail on main's compositor and pass with the change.
  - Ruled: the default stays on whole steps until the owner has compared the two ways on a real panel; stages 1 and 2 land together after one outside reading by both harnesses, shared with the compositor agent's branch.
