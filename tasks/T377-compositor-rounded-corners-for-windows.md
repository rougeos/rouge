---
id: T377
title: Compositor: rounded corners for windows drawn by the GPU and at fractional scales
status: in-progress
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-29T18:53Z
blocked: The laptop: one look at rounded windows there. Everything else is on main.
---

## Goal

On the laptop, windows have square corners. The owner, 2026-12-22, relayed by the Mac hardware coordinator from the visual test on the hardware:

"the windows don't have rounded corners. But I'm sure the kit coordinator is aware."

The coordinator looked at the hardware pictures (scale 1.75, 1.5 and 2): the Tasks window and the Demo window both end in square corners, while the control socket reports `radius: 18, radius_drawn: 18` for them.

The cause is a limit the compositor's README states: corners are cut by multiplying a copy of the client's pixels by the painter's mask, which works only for a shared-memory buffer shown whole. A window drawn by the GPU (a dmabuf, which is every app of ours on real hardware) or shown through a viewport (every fractional scale) keeps square corners "until the GLES path that clips in a shader". That path was never made a task. The checks run on software rendering with shared-memory buffers, so they pass.

It is the look of every window on the first machine the owner tries.

## Done when

- [x] On the GLES renderer a window with a declared radius has rounded corners whatever its buffer (shared memory, dmabuf) and whatever the scale (1, 1.25, 1.5, 1.75, 2), clipped in a shader; its shadow follows the same shape
- [x] The pixman renderer keeps today's mask path, and says so where it cannot round (a dmabuf never reaches it)
- [x] The control socket's radius_drawn says what is really drawn: 0 where the corners are square
- [x] A check on the GLES job reads the corner pixels of a window whose buffer is a dmabuf or goes through a viewport, at 1 and 1.5, first seen failing on main
- [ ] The coordinator has seen it on the image in the GPU virtual machine, and the Mac hardware coordinator has confirmed it on the laptop

## Log

- 2026-12-22T00:53Z Started on kit/t377-gles-corners from main at 95f1de51.
- 2026-12-22T00:54Z Consistent with the cause: the Mac hardware coordinator reports that our apps hand the compositor dmabuf buffers on the laptop, which is the case the mask path cannot round.
- 2026-12-22T01:05Z The check is written (step corners_any of the headless check), and is running on the remote machine against main's compositor.
  - A window drawn through a viewport (a buffer of twice its size at 1; of the scale's size at 1.5, 1.75 and 2), its radius declared through the shape protocol.
  - On GLES: outside each corner's curve, the background; inside, the window; the shadow drawn; radius_drawn the radius.
  - On pixman: square, radius_drawn 0, and one line in its log saying so.
  - On GLES: a shared-memory window's corners by the shader against pixman's mask path, at 1 and 2, the largest difference printed.
  - No dmabuf: the headless backend offers linux-dmabuf only with a hardware render node, so a viewport stands in. The mask path refuses both for the same reason, and the shader does not look at the buffer.
  - The test painter's corner mask is now the design's continuous corner, anti-aliased (it was a hard quarter disc), so the comparison is with the curve kit's painter draws.
- 2026-12-22T01:05Z The check fails on main (95f1de51 with only the check applied, the remote machine, GLES on llvmpipe and pixman). The failing lines:
  - FAIL gles at 1: a window drawn through a viewport (600x400 shown at 300x200 points): outside each corner's curve, what is behind it: [(51, 85, 170) x4]; inside, the window: [(51, 85, 170) x4]
  - FAIL gles at 1.5 (450x300), at 1.75 (525x350) and at 2 (600x400): the same, the window's color outside every curve.
  - FAIL pixman at 1, 1.5, 1.75 and 2: square corners as expected, but radius_drawn 16 (it is 0 in what is drawn), and nothing in its log (0 lines).
  - Passing on main already: the shadow is drawn 3 points out of the left edge at every scale on GLES (item 5: the painter's shadow is there; on the laptop it was hidden by the square corners over it).
  - Main's corners on GLES and pixman are both the mask path today: the largest difference between them at 1 and 2 is 1 of 255 (the background's rounding).
- 2026-12-22T01:20Z The shader path is built (on the branch, not pushed yet), and the check passes on the remote machine (GLES on llvmpipe):
  - How: Smithay's custom texture shader at our pin (compile_custom_texture_shader), set as the frame's texture program (override_default_tex_program) only while the damage inside the round corners' squares is drawn; the rest of each surface is drawn by the default program, blending and opaque fast path as before. Same pass, same target: no pass of its own, no copy.
  - Why this and not a pixel shader element: a pixel shader draws its own colour, it cannot sample the client's texture; the texture shader receives the client's texture whatever it is (shared memory, dmabuf, external), with Smithay's own variants (EXTERNAL, NO_ALPHA).
  - The curve: the design's continuous corner (the renderer fork's sd_continuous, the same formula), at the radius times the scale in device pixels, coverage = signed distance + half a pixel, clamped. Subsurfaces are cut the same; popups are not. A stuck window's dark layer is cut the same (one black pixel stretched, through the same program).
  - The fragment's position comes from the inverse of the frame's projection and viewport, so an output transform or the shrink way's inner pass are cut right.
  - PASS gles at 1, 1.5, 1.75 and 2 (a buffer through a viewport): outside each corner's curve the background (41, 46, 59); inside, the window (51, 85, 170); the shadow drawn (0, 0, 0) 3 points out; radius_drawn 16.
  - Shader against pixman's mask path, the same shared-memory window drawn at its scale: largest difference 8 of 255 at 1, 12 of 255 at 2 (where the mask's piece stops at the radius and the curve goes on to 1.25 times it, and 8-bit rounding).
  - A first run found a panic of mine on pixman (the new log line read the window's id while its data was borrowed): fixed before anything was pushed.
  - Now running: clippy and the whole check on both renderers.
- 2026-12-22T01:45Z Cost, six framed windows at 800x600 drawn in full, 100 frames, GLES on llvmpipe on the remote machine (the check's window_frames timing), five runs each:
  - Before (main's mask path, corners copied from shared memory): mean 4.93, 5.97, 5.41, 5.35, 5.02 ms; p95 6.73, 6.98, 6.96, 6.89, 6.69 ms.
  - After (the shader path): mean 5.04, 5.18, 5.23, 4.57, 4.34 ms; p95 5.45, 5.77, 6.83, 4.97, 5.05 ms.
  - So no cost seen on llvmpipe, rather a little less (no corner copies, no three-rectangle cut). No render pass is added: the corners' squares are drawn in the frame's own pass with another program.
  - A real GPU's time is still to be seen on the laptop.
  - Main merged in (the check in four parts, T365); the new step has its time in the check's table.
- 2026-12-22T01:46Z Ready at b17687ab (main merged in), not pushed yet: the coordinator asked to wait for the warm-up fix of the check (T380) on main, then merge it and push once.
  - Re-run after the merge (remote): corners_any passes on GLES and pixman, now at 1, 1.25, 1.5, 1.75 and 2; clippy with warnings as errors clean; window_frames, stuck, shapes, shape_review and server_frames green on both.
  - Not verified here: a real GPU, a dmabuf client, and the curve against kit's own painter's mask on a real panel.
- 2026-12-22T01:46Z checked: The pixman renderer keeps today's mask path, and says so where it cannot round (a dmabuf never reaches it)
- 2026-12-22T01:46Z checked: The control socket's radius_drawn says what is really drawn: 0 where the corners are square
- 2026-12-22T01:46Z checked: A check on the GLES job reads the corner pixels of a window whose buffer is a dmabuf or goes through a viewport, at 1 and 1.5, first seen failing on main
- 2026-12-22T01:47Z The fix is built (b17687ab, not pushed: it waits for the check's warm-up fix, T380). Both outside readers were started on its source change by the coordinator at 01:48Z, from empty folders outside the repository.
- 2026-12-22T01:52Z Pushed kit/t377-gles-corners at 120d6ac3 (main at fa8e1340 merged in, with the warm-up fix of T380; the one conflict was the check's time table, both entries kept). The desktop workflow's run 50948491731/50948491629 started; the desktop one is 50948491629.
- 2026-12-22T01:55Z The first outside reader's findings (correctness; it declined the hostile-input reading, which the second reader has), passed to the agent with the coordinator's ruling on each:
  - medium: surfaces that overlap in a corner are each multiplied by the corner's coverage, so the anti-aliased ring is too opaque (a subsurface over the root; the dim layer). To be measured; the opaque case fixed by not drawing the lower surface there; no intermediate target now.
  - medium: a geometry change can leave stale corner pixels (the redraw key omits the clip's size). To fix.
  - medium, in the software renderer's older path: a subsurface over a corner shows the root's pixels; its corner cache omits the geometry. To fix or decline.
  - low: radius_drawn reports eligibility, not what was drawn, in three fallback cases; the dim's pixel buffer survives recovery. To fix.
  - not established by the reader, to be checked by the agent: a single-pixel buffer (texture program or solid), an opaque-format buffer's corner.
  - found correct: the program restored on every path, uniforms, popups and cursor untouched, small sizes, the inverse projection, alpha, opaque regions.
- 2026-12-22T01:56Z The second outside reader's findings (it did the hostile-input reading and found no way to crash the compositor, read another client's memory, or leave the corner program in place for another element), passed to the agent with rulings:
  - medium: stale corners on a geometry change with no element damage, three triggers (the same fault as the first reader's). The fix damages only the old and new corner squares, not the whole output, which also answers its point that a client flipping its radius each frame forces full repaints.
  - medium: radius_drawn overstated in three more software-path cases (another shm format; a root buffer smaller than the geometry; no mask piece).
  - low: unchecked integer arithmetic at extreme coordinates; the dim buffer not freed.
  - low, latent: a single-pixel buffer is drawn as a solid, not through the texture program; that protocol is not offered today, so a note where it would be enabled.
  - not assessed by it, asked of the agent: whether the hardware backend's renderer can change after start; the cost of a shrink reset.
  - Both raw readings are kept untracked in build/t377-review/.
- 2026-12-22T01:57Z The two outside readings are in (the coordinator's rulings, by agentcom). The plan: each finding gets its check first, seen failing on the pushed head, then the fix; one push when all are answered.
  - Overlapping surfaces in a corner get coverage twice (a subsurface, the dark layer): measure the ring; skip a lower surface where an upper one is opaque in a corner; the dark layer applied in the shader there.
  - A change of the cut (size, origin, radius) with no element damage: the rounded element damages its old and new corner squares, no full redraw; the damage measured before and after for a resize step and a radius flip.
  - Pixman: decline when a subsurface reaches a corner; the corner cache keyed on the geometry; refuse other formats and geometry outside the buffer.
  - radius_drawn from what was drawn.
  - The dark layer's pixel freed on recovery; saturating arithmetic with a unit test at the extremes.
  - ARGB and XRGB both checked; single-pixel buffers (not offered) and external textures (not reachable headless) written as limits.
- 2026-12-22T01:59Z The outside readings' checks (step corners_review, and a unit test), run on the remote machine against the pushed code (120d6ac3 plus the checks and a damage counter):
  - FAIL gles at 1: an opaque subsurface over the root's corner: largest difference 27 of 255 from the curve over the background (alone: 1). At 2: 28 (alone: 1).
  - FAIL gles: a stopped window's dark layer: largest difference 60 of 255 in its corner.
  - FAIL gles: damage of a radius flip (16 to 17): 522148 pixels, more than the whole output (480000; the shrink reset and full redraw); a resize step: 80352.
  - FAIL pixman: a subsurface over a corner shows the root's pixels there ((51, 85, 170) where the subsurface is grey), radius_drawn 16.
  - FAIL pixman: with no painter, square corners but radius_drawn 16.
  - FAIL unit test round_squares_at_the_extremes: attempt to add with overflow in squares().
  - PASS already: the three geometry triggers (grown with no new buffer, shrunk over a subsurface, grown over an opaque subsurface): the root's crop changes size with the geometry, so the damage tracker redraws its old and new area. The fix is made all the same (the cut's damage follows the cut).
  - PASS: an ARGB buffer through a viewport is cut like an XRGB one (1 of 255); wp_single_pixel_buffer is not offered.
- 2026-12-22T02:07Z The desktop run on the pushed head 120d6ac3 (run 50948491629): success, all four parts.
- 2026-12-22T02:27Z The fixes, each against its check (remote machine, OpenGL ES on llvmpipe and pixman):
  - Overlap, an opaque subsurface over the root's corner: a surface is no longer drawn in a corner where one of the same window in front of it is opaque. Largest difference from the curve over the background 27 and 28 before (at 1 and 2), 1 and 1 after.
  - Overlap, the dark layer: drawn outside the corners only, and in them by the program over what it draws. Largest difference 10 before (the check's first version pressed twice and saw no dark layer: corrected, then run again on the old code), 1 after.
  - A change of the cut: the old and new corner squares are damaged by the rounded element, measured from the last frame drawn on the output (a picture or a timing pass does not move it on); no full redraw. Damage of a radius flip: 522148 pixels before (more than the 480000 of the output), 88160 after, mostly the shadow, which is redrawn. A resize step: 80352 both.
  - A window that starts or stops being cut is still drawn in full once: one frame.
  - Pixman: square corners and radius_drawn 0 when a subsurface reaches a corner (was the root's pixels there, radius_drawn 16); also for a format other than ARGB or XRGB and a geometry outside the buffer. The corner copies are keyed on the geometry too.
  - radius_drawn is what the last frame drew: 0 with no painter on pixman (was 16). One existing check (the radius bounded by half the side) now waits for a frame before reading it.
  - The dark layer's pixel is freed when the window answers again.
  - squares() saturates: the unit test at the far ends of the coordinates panicked (overflow), and passes now.
  - Limits in the README: wp_single_pixel_buffer (not offered, comment where the globals are made; the check sees it absent); external textures cannot be reached headless; two translucent surfaces over each other in a corner are each cut.
  - The screen's renderer is chosen once at start (udev.rs) and never replaced, so shader_corners set once holds. ShrinkCache::reset sets its age to 0: the next shrink-way frame is composed in full, once.
- 2026-12-22T02:52Z The whole check on the merged tree (main at 439a132f, with T106 and T370), remote machine: OpenGL ES PASS 0 failed, pixman PASS 0 failed; clippy with -D warnings clean; 48 unit tests pass. Step times: corners_review gles 8.3 s, pixman 1.2 s.
  - Pushed kit/t377-gles-corners at 39fa9fd0, once, no job named: desktop run 50957775648 in progress.
- 2026-12-22T03:00Z The desktop run on 39fa9fd0 (run 50957775648): success, all four parts.
- 2026-12-22T03:01Z Both outside readings answered (39fa9fd0, four-part run 50957775648 green; main merged with cursor recognition and the touchpad settings). The coordinator read the changes to the drawing code and asked for one more thing before the merge: the new list of regions hidden by an opaque surface in front grows with every surface of a window and is copied for each, so a client with very many opaque subsurfaces over a corner costs the compositor their number squared each frame. To be bounded (no duplicate rectangles, a cap of the list), with a check that compares a frame's time with the subsurfaces over a corner and away from it. No third outside round: the finding is the coordinator's and the check is its proof. The cursor offset fix (T382) lands first meanwhile.
- 2026-12-22T03:07Z The coordinator's own reading, a client's lever: the list of what hides a surface in a corner grew by a rectangle per opaque surface and was cloned for each, so N opaque subsurfaces over a corner cost N squared a frame.
  - Check first (gles corners_review): 6000 opaque 8x8 subsurfaces stacked over the corner against the same stacked in the middle, a frame drawn whole (median of 30), bound twice the middle plus 1 ms.
  - FAIL before the fix: 17.34 ms over the corner against 4.32 ms in the middle. At 2000 the gap was within the bound (4.63 against 2.12 ms), hence 6000; the probe makes them in a few seconds with a round trip each hundred.
  - The fix: no rectangle that one already in the list holds, at most 32 a window; past that a surface is cut as if nothing were in front of it.
  - The compositor bounds no number of subsurfaces a client may have: the README's limits now say subsurfaces among the unbounded objects.
- 2026-12-22T03:07Z After the bound (remote machine): 6000 subsurfaces over the corner 5.50 ms against 4.23 ms in the middle, PASS; the overlap and dark-layer differences still 1 of 255; corners_review, corners_any, stuck and shape_review 0 failed on both renderers; clippy clean. Waiting for the coordinator to name main's commit with T382 before the merge and the one push.
- 2026-12-22T03:08Z The bound the coordinator asked for is built (committed locally, pushed after the cursor offset fix is on main). The check first: 6,000 small opaque subsurfaces stacked over one corner against the same stacked in the middle of the window, a whole frame drawn, median of 30; before the fix 17.34 ms over the corner against 4.32 ms in the middle (fails the bound of twice the middle plus 1 ms); after it 5.50 ms against 4.23 ms. The fix: a rectangle already held by one in the list is not added, and the list is capped at 32 a window; past the cap a surface is cut as if nothing were in front of it.
  - The compositor bounds the number of subsurfaces a client may have nowhere; the README's paragraph on floods now says so, with this measurement.
- 2026-12-22T03:09Z The bound's check, judged only on an unloaded machine (UNJUDGED otherwise, as the frame time checks): 5.79 ms over the corner against 4.28 in the middle, PASS. Over four runs the middle median was 4.23 to 4.32 ms; the corner 17.34 before the bound, 5.50 and 5.79 after.
  - corners_review measured with it: gles 10.2 s, pixman 1.2 s (table: 15 and 2). With four parts, gles corners_review falls in part 3, pixman in part 1 (parts of 291 to 292 s).
- 2026-12-22T03:38Z Merged main at c4222a49 (T382) cleanly. Whole check on the merged tree, remote machine: OpenGL ES and pixman PASS 0 failed; 48 unit tests pass; clippy found one manual multiple-of in the probe, fixed, then clean.
  - The overlap bound on that tree: 5.52 ms over the corner against 4.48 in the middle (free cores 17.9 and 18.0, waited 2% and 4%).
  - In four parts both corners_review steps fall in part 2 (parts of 294 to 295 s).
  - Pushed kit/t377-gles-corners at 00c0e653, once, no job named: desktop run 50964836774 in progress.
- 2026-12-22T03:47Z The desktop run on 00c0e653 (run 50964836774): success, all four parts. On the hosted runner the overlap bound was judged and passed: 13.13 ms over the corner against 12.55 ms in the middle, 4 free cores, no waiting.
- 2026-12-22T03:48Z On main (6aec579e), landed by the coordinator on run 50964836774 (four parts green on the head merged with the cursor fix), after reading the bound in the code: the list of hidden rectangles holds at most 32 and no rectangle that another already contains, so the work stays linear in a client's number of surfaces. On the hosted runner the overlap bound was judged: 13.13 ms over a corner against 12.55 ms in the middle.
  - Not in the image pin now building (named before this run ended); it goes in the pin after.
  - Not yet verified: a real GPU and a client that hands GPU buffers. Asked of the Mac coordinator on the laptop's trial compositor, at its scale of 1.75, at a pause in the owner's scroll trial.
- 2026-12-22T03:53Z The Mac hardware coordinator ran the compositor at 6aec579e on the Apple Silicon laptop (GPU, dmabuf clients) at scale 1.75 (its report, by agentcom):
  - Every corner of the framework's GPU windows, light and dark, round and anti-aliased: no fringe, no square corner behind, the shadow following the curve; radius_drawn 18 as declared.
  - About 1.1 ms a frame at 60 Hz with six GPU windows and an animating client: no slowdown seen.
  - A plain GLES client that declares no radius keeps square corners, as it should; no rounding line in the log.
  - So dmabuf windows are rounded on a real GPU at 1.75; 1, 1.25, 1.5 and 2 on a real GPU are not yet seen (headless only, with shared-memory buffers through a viewport).
- 2026-12-22T03:54Z checked: On the GLES renderer a window with a declared radius has rounded corners whatever its buffer (shared memory, dmabuf) and whatever the scale (1, 1.25, 1.5, 1.75, 2), clipped in a shader; its shadow follows the same shape
- 2026-12-22T03:54Z Confirmed on the laptop by the Mac hardware coordinator, trial compositor at 6aec579e, scale 1.75, real GPU, our apps handing their buffers from the GPU: every corner round and smooth on light and dark windows, no fringe, no square corner behind, the shadow following the curve; radius_drawn equal to the declared radius. About 1.1 ms a frame at 60 Hz with six GPU windows and another client animating; no slowdown. A plain GPU client that declares no radius keeps square corners, as it should.
  - Item 1 checked by the coordinator on that and on the workflow's check at 1 and 1.5.
  - Still to see: a maximized or tiled window, a popup and a menu over a corner on the real GPU (asked for when convenient), and the coordinator's own look on the image in the GPU VM at the next pin.
- 2026-12-22T05:34Z The agent's work is finished and on main; what is left is the coordinator's own look on the image, and the task waits for that, not for the agent. The image's first pin (3c5ef172) is older than this change, so its pictures show the older mask path only. The second pin (8af969d2) holds it: its image run is in progress, and the coordinator looks at a window drawn by the GPU in that image's virtual machine when it is green.
- 2026-12-22T05:34Z assigned: coordinator
- 2026-12-22T06:28Z The image at the second pin (run 50980325407) holds the compositor with the GPU-drawn window corners; its desktop gate passed 18 of 18 and the coordinator looked at its picture: four windows with round corners, the strip, the pointer. That run draws on a software GPU. The last item, a look on a real GPU in the GPU virtual machine, waits for the image to be on main.
- 2026-12-23T21:58Z The one red line of corners_review (over a corner 9.35 ms, between 3.02 and 3.09 for the other two places) did not come back: 25 rounds on a hosted runner, none failed. In 3 of them every figure was about 8 ms in place of 4, with the cores free: the machine itself has two speeds.
  - The bound stays. A round over it is now taken again, twice at most: what a corner costs would be there in each of them. In the fifth tree.
- 2026-12-23T22:44Z The check takes a round over its bound again, on main in 7460894b9.
- 2026-12-28T01:38Z blocked: The laptop: one look at rounded corners there, together with T431's trial. Everything else is on main.
- 2026-12-29T18:53Z blocked: The laptop: one look at rounded windows there. Everything else is on main.
