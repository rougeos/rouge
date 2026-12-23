---
id: T573
title: Compositor: draw only the part of a shell piece's surface that it has drawn into
status: done
owner: t194-overlays
area: kit
created: 2026-12-22
updated: 2026-12-23T00:21Z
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
- 2026-12-22T23:09Z The backend's drawnAreas prop, written; one remote job started on 6dbde142 (the coordinator's word, #3268).
  - The job builds kit against the renderer's source with the accessor patch, by path, and runs the compositor's checks and the bar's.
  - What is in it:
  - kit_core: ShellSurface.drawnAreas, up to 4 rectangles in points, edges outward to whole points; none, more than 4 or none left: the whole surface. React prop and docs (shell-surfaces.md, protocol.md, changes.md).
  - backend-rune/src/drawn.rs: the planner (growth sent in after_batch before the tree's frame, the smaller set after its first presented frame, then one frame asked), a new layer surface found by its address and told the set; the closure at the call only builds, sends and flushes, said in a comment. A debug_assert and a unit test of the invariant over 2,000 random runs.
  - The menu bar: CENTER_MOST (the panel's 320 by 90 with 24 a side for the spring), the bar and that box as a constant set, and a debug check that the pill at its start, rest and overshoot lies inside.
  - The compositor: picture_redrawn (the scene drawn again in full) to compare with the frames as drawn; the drawn step at scale 1 and in the shrink way at 1.5; a set before the first configure and one after the layer object is gone, both taken; a new layer surface on the same wl_surface; the step in the check's list.
  - frame_cost.py: the bar 28, 126 drawn whole and 126 drawn in part, on both painters.
- 2026-12-22T23:19Z Remote run 20261222-230926-ce52 on 6dbde142: passed, 285 s, outputs removed.
  - Compositor: build, 9 unit tests, clippy clean. Step drawn: 0 failed on pixman (9.7 s) and gles (9.8 s), scale 1 and the shrink way at 1.5. Each change of the part: the screen as drawn equals the scene drawn again, 0 pixels differ. The races (no configure yet; layer object gone) taken with no error. A new layer surface on the same wl_surface starts whole.
  - Kit against the renderer with the accessor patch, by path: applied, the addon built; kit-core's shell tests pass; the planner's random invariant test passes; its hand-written test failed on its own first step (the planner starts from a whole surface, the test did not). Fixed in 2f142614, not run again.
  - The bar's part of the behaviour suite: all PASS (caps-lock pill FIXED, as before). The bar's set reached the compositor: [[0,0,1463,28],[548,28,368,98]], 2 parts.
  - frame_cost.py at 2560x1600 and 1.75, window dragged under the bar's clear part, median of about 400 frames, then full redraws:
  - pixman: 28 tall 6.99 ms, 126 whole 7.36, 126 drawn 7.31; full redraw 3.75, 4.12, 3.89.
  - gles: 0.35, 0.36, 0.36; full 2.71, 3.13, 2.96.
  - The gap between 28 and 126 whole is 0.4 ms in this run, not the 3.4 ms T555 measured. The window passes under the declared middle box, which is still blended.
- 2026-12-22T23:20Z The fork patch builds and the framework's side works against it (the bar's set reached the compositor, 2 parts); the races are cases in the check (a closed layer surface, one with no first configure: accepted, no error); the framebuffer equals a full redraw after every change on both painters.
  - But the saving is not reproduced: at 2560x1600 at 1.75 on the cpu painter, a window dragged under the bar costs 6.99 ms a frame with a 28 pt bar, 7.36 with the 126 pt surface whole and 7.31 with the set declared. The gap is 0.4 ms, not the 3.4 ms this task was created on, and nothing on the gpu.
  - The coordinator holds the fork patch and everything else until one interleaved measurement (three variants, two scenes, both painters, two sizes, and the earlier scene rebuilt). If the gap stays under about half a millisecond everywhere, the work stops on its branch: a protocol, a fork patch and a timing rule are not worth it.
- 2026-12-22T23:22Z The coordinator stopped the fork patch until the saving is measured (#3287): one job, interleaved rounds.
  - frame_cost.py rewritten: three bars (28, 126 whole, 126 drawn), scenes middle (T555's, a window under the middle), side (a window under the clear part only) and pill (the bar's own frames), and 100 full redraws; both painters; 2560x1600 at 1.75 and 1920x1080 at 1; 5 rounds taking every case in turn.
  - The clock's tick is not measured apart: it draws inside the 28 pt strip, where the three bars are the same; the pill stands for the bar's own frames.
  - T555's 3.4 ms came from this same script and scene (remote run 20261222-195944-ebf1): its 28 pt bar took 4.05 ms then, 6.99 ms in today's run, its 126 pt bar 7.42 then, 7.36 today.
  - Job started on 18b94fde.
- 2026-12-22T23:49Z The saving, measured: remote run 20261222-232209-2c73 on 18b94fde, passed, 24 min, outputs removed.
  - 5 interleaved rounds, medians of each round's frames; least / median of the 5, in ms. Bars: 28, 126 whole, 126 drawn.
  - 2560x1600 at 1.75, pixman:
  - middle: 5.01/5.03, 4.19/5.03, 3.31/5.24; rounds of 126 whole run 4.2 to 6.4.
  - side: 1.59/3.99, 2.56/3.79, 1.67/3.91; rounds run 1.6 to 5.1.
  - pill (the bar's own frames): -, 0.84/0.95, 0.41/0.47.
  - full redraw, no window: 0.23/0.30, 0.50/0.57, 0.31/0.39.
  - 1920x1080 at 1, pixman: middle 0.39, 0.48, 0.76; side 0.38, 0.50, 0.33; pill -, 0.44, 0.21; full 0.21, 0.36, 0.24 (medians).
  - gles, both sizes: middle and side 0.24 to 0.43 for all three; full 2.14 against 2.14 and 1.32 against 1.27.
  - gles pill: 126 drawn 1.16 and 1.02, against 0.29 and 0.36 whole: drawing the pill through the cut costs about 0.7 to 0.9 ms more a frame on llvmpipe.
  - Reading:
  - With a window moving, the gap between the bars is below the rounds' spread (1 to 2 ms on pixman at 1.75), in both scenes.
  - The set halves the bar's own frames on pixman (0.47 ms saved at 1.75, 0.23 at scale 1) and the full redraw (0.18, 0.12), and costs 0.7 to 0.9 ms on gles's pill frames.
  - T555's 3.4 ms came from one round of this same scene: the day, not the scene.
- 2026-12-22T23:50Z done
- 2026-12-23T00:21Z Cleanup asked by the coordinator: the renderer's scratch copy removed from the worktree (447 MB); the compositor's build on the remote slot (2.7 GB) removed, with build/t573 and compositor-libs (run 20261223-000631-8e29). Nothing more on the branch, head 18b94fde.

## Result

Stopped with a measurement; not landed. The work stays on its branch (kit/t573-drawn-areas, head 18b94fde).
The saving it was started for was not there. The first reading (3.4 ms a frame more for the bar's 126 pt surface on the CPU painter) was one round on one day.
Five interleaved rounds on the build machine (job of 2026-12-22, about 200 frames a case), at 2560 by 1600 and 1.75 on the CPU painter: a window moving under the bar, medians 5.03 ms with a 28 pt bar, 5.03 with the 126 pt one whole and 5.24 with the cut, the rounds of each scattering by 1 to 2 ms; a frame redrawn whole 0.30, 0.57 and 0.39 ms. On the GPU painter the three are within 0.05 ms, and the cut made the bar's own frames about 0.8 ms slower.
The rule the coordinator had set before the measurement: under about half a millisecond on the CPU painter and nothing on the GPU one, in every scene, and the work stops. The one saving, about 0.47 ms on the bar's own frames on the CPU painter, is at that line and is paid back on the GPU painter.
What exists on the branch, should a piece with a much larger clear margin need it: the protocol, read by both outside readers; the compositor's side with its check; the backend's part; the renderer accessor as a proposed patch (never pushed to the fork); and the measuring script.
main's text is corrected (78966be5): the bar's README and the plan no longer say the cost exists or that this work lifts it.
