---
id: T573
title: Compositor: draw only the part of a shell piece's surface that it has drawn into
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-22
updated: 2026-12-22T22:57Z
---

## Goal

The menu bar's surface is 126 pt tall so that an overlay can come out of the bar with no wait, and all but its top 28 pt is clear when nothing is out.

Measured on 2026-12-22 (T555, the bar's frame-cost script, 2560x1600 at scale 1.75, a window moving under the clear part):

- CPU painter: 4.05 ms a frame with the 28 pt bar, 7.42 ms with the 126 pt one (worst 7.84 and 11.89).
- GPU painter: 0.23 against 0.27 ms, within noise.

The compositor blends every row of the clear part wherever the screen under it changes. A keyed shell piece knows which part of its surface it has drawn into; the compositor should draw only that.

More pieces will have clear margins (notifications, the control center, the launcher), so this is the compositor's to solve once.

## Done when

- [ ] A keyed shell piece tells the compositor which part of its surface is drawn, on its feed, and the compositor draws nothing outside it
- [ ] On the CPU painter the 126 pt bar with nothing out costs within 10% of the 28 pt bar with a window moving under it (the bar's frame-cost script), and no more on the GPU painter
- [ ] A piece that draws outside what it declared is clipped, never trusted: a check
- [ ] Checked by the coordinator and on main

## Log

- 2026-12-22T20:08Z assigned: bar agent
- 2026-12-22T20:08Z Given to the bar's agent, after the bar's overlay lands; its design comes to the coordinator in ten lines before any code.
- 2026-12-22T20:09Z The design, agreed with the coordinator before any code: a small private protocol offered only to the shell's own pieces, one request listing the rects a surface draws into, applied with the surface's next commit; the compositor crops the surface to them (at most 8, clamped; more means the whole surface). The piece declares the rects itself, as a prop; nothing is worked out from what the renderer drew, so a shadow cannot be clipped quietly. No change to the renderer fork. Both outside readers read the protocol and its handling before it merges. A check compares the bar's pictures with the prop on and off: identical.
- 2026-12-22T22:28Z started
- 2026-12-22T22:28Z assigned: t194-overlays
- 2026-12-22T22:32Z Started on branch kit/t573-drawn-areas, from main with the bar's half (91b544f6).
  - The protocol rouge-shell-piece-v1.xml and its handler drawn.rs are written (5c425bca) and sent to the coordinator for the two outside readers, before any wiring or build.
- 2026-12-22T22:33Z Started by the bar's agent on kit/t573-drawn-areas. The protocol's XML and its handler are written, not wired and not compiled; the coordinator read both and sent them to both outside readers before anything more is built.
  - The coordinator's own points went to the agent: no entry inserted on every surface's commit, the layer's box damaged when the declared part changes (with a check in both directions), every other reader of a layer's elements listed, and the frame cost measured before and after.
- 2026-12-22T22:33Z started
- 2026-12-22T22:36Z Coordinator's first points on the protocol and handler, folded in (3e8d4d57, not built):
  - A commit reads the surface's data without inserting it; only set_drawn inserts.
  - The protocol says it in one line: a set with no rectangle inside the surface draws nothing (the report shows [] against null).
  - The disjoint parts use subtract_rects_many, as render.rs does at the pin.
  - Two calls are still from memory and are confirmed at the first remote build: get_role with LAYER_SURFACE_ROLE, and Id::from_wayland_resource.
  - Listed every place that takes a layer's elements or box, for the coordinator. Wiring waits on the outside readers.
- 2026-12-22T22:39Z Both outside readers read the protocol and its handler before anything was wired. Neither refused.
  - What they found, all ruled by the coordinator and given to the agent:
  - the fallback past 32 parts drew outside what was declared: replaced by a provable bound (at most 4 rectangles, cut into bands);
  - a declared set could be applied with the wrong commit: it travels with its commit through the library's cached surface state;
  - one unit test was wrong as written;
  - the state outlived a layer surface destroyed and made again on the same surface: cleared with the role object;
  - a set changed with no new buffer needs a frame scheduled.
  - The readers differ on what the damage tracker repaints when the declared part changes, and one says a change in the number of parts repaints the whole output behind the bar: the first build measures it before a cure is chosen.
  - Sound, by both: the arithmetic, the array's encoding, the subsurface and popup handling, the bounds on work and memory.
- 2026-12-22T22:46Z Both readings folded in and wired (1976fead, merged with main at 9a7a43e8, [skip ci]):
  - The set is in the surface's cached state (Smithay's Cacheable), so a delayed commit applies its own set.
  - At most 4 rectangles; parts are horizontal bands of merged intervals, at most 28, with no fallback.
  - The declaration goes with the layer surface object; a commit that changes it schedules a frame.
  - Each layer is drawn through the cut; a layers report on the control socket; the frame log keeps the last frame's damage.
  - The probe client has piece commands; a step 'drawn', asked only, measures each change's damage.
  - First remote build started: build, unit tests, clippy, then the measurement on both painters.
- 2026-12-22T22:50Z Damage measured at the pin (remote run 20261222-224557-9f74; both painters, 800x600, a wallpaper and a window behind; changes with no buffer and no damage):
  - Both directions repaint by themselves: no extra element is needed.
  - Whole to 1 part damages only the layer's box (120000 px).
  - Every change of the number of parts (1 to 2, 2 to 1, to empty, to whole) damages the whole output (480000 px): the elements behind move in the stacking order.
  - The same set again draws no frame.
  - Pictures, the [] and null cases and the protocol error pass on both painters.
  - The frame cost at 1920x1080 and 3840x2160 is being measured (remote run 20261222-224958-d2e4).
  - Proposed renderer patch on the branch for the coordinator: kit/patches/rune/proposed/layer-surface-accessor.patch.
- 2026-12-22T22:56Z Cost of a change of the number of parts (remote run 20261222-224958-d2e4; a wallpaper, a window, the bar 126 tall):
  - CPU painter: 1920x1080, the pill's first and last frames 2.3 to 2.7 ms (a whole frame 1.5 ms); 3840x2160, 11 to 11.4 ms (a whole frame 4.4 ms).
  - gles frame times are submissions only, not trusted.
  - Unit tests 9/9 and clippy clean; the drawn step passes on both painters.
  - Proposed to the coordinator: a constant set for the bar (its strip and the pill's largest box), so the number of parts never changes.
- 2026-12-22T22:56Z Measured on the build machine, both painters: a change of the declared part repaints by itself, in both directions, with no new buffer; but a change in the number of parts repaints the whole output for one frame (the pill's part opening or closing: 2.5 ms at 1920x1080 and 11 ms at 3840x2160 on the CPU painter, against 1.5 and 4.4 ms for an ordinary whole frame).
  - So the bar declares a constant set, its strip and the largest box its center ever takes: the number of parts never changes, no timing rule is needed during animations, and the cost is that the center's box (about 6% of the clear area) is still blended. The agent's proposal, accepted by the coordinator.
  - A cure in the compositor for a changing number of parts waits until a piece needs one.
- 2026-12-22T22:57Z The renderer patch that lets the framework name a shell piece's surface to the compositor was read whole by the coordinator against the fork's source: accepted as shaped (a call that lends the two pointers for its own length, the surface's teardown waiting meanwhile).
  - Before it goes on the fork: one build against it on the build machine, and the compositor's answer when a declaration arrives for a surface it has just closed, which must not be a protocol error.
