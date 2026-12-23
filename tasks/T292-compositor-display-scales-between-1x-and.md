---
id: T292
title: Compositor: display scales between 1x and 2x, exact and drawn-at-2-and-shrunk, with a switch
status: done
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-22T13:43Z
---

## Goal

The owner, 2026-12-21 (T268): "we'll also do a test with a full 2x scale that we scale down. I haven't fully decided. Avoiding this kind of pixels is also why there are benefits to that approach."

So the compositor offers both ways of reaching a scale between 1 and 2, with a switch to compare them on a real screen:

- exact: an app that can draw at any scale draws at the exact scale and is shown one for one (D205's trial);
- the macOS way: every app is told 2, and the screen's picture is shrunk.

It also offers the scales of D208 (steps of 25 percent nudged so the screen divides into whole points), picks the default from the screen's density, and rounds positions consistently.

Placed after fullscreen and window frames in the desktop's plan; it needs a real screen between 1x and 2x to judge.

## Choice

Display scale between 1 and 2: both ways run on the laptop, and the last open item is yours, the comparison on a real screen.

You said (2026-12-21): "we'll also do a test with a full 2x scale that we scale down. I haven't fully decided."

To compare, on the laptop, in a terminal of the play session:

- `rouge-session scale dev 1.5 exact`: every app draws at 1.5 itself
- `rouge-session scale dev 1.5 shrink`: every app draws at 2 and the picture is scaled down, as macOS does
- `rouge-session scale dev default`: back to the panel's own scale

Things worth looking at in each: small text, one-pixel lines and separators, window edges side by side, and how it feels to drag a window.

Known today, so that neither way is judged on it: windows have square corners on the laptop (being fixed, T377).

1. Exact: apps draw at the fractional scale
2. Shrink: draw at 2, scale the picture down
3. Keep both, with a switch in Settings
4. Not compared yet; ask me again later

## Answer

- 2026-12-22T13:42Z option 1: Exact: apps draw at the fractional scale; It's honestly very close. Let's do exact for now. I might do more tests with different displays in the future, so maybe keep it fairly easy to switch. No need to expose in settings though.

## Done when

- [x] The compositor runs at 1.25, 1.5 and 1.75 in both ways, switched without a restart
- [x] Checks: a window's pixels one for one in the exact way; no gap or blur between neighbors at 1.5
- [x] The owner has compared both on a real screen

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
- 2026-12-21T06:18Z For the outside reading (coordinator's ruling, 06:14): what a client can reach in T292, and the bound on each.
  - wl_compositor is offered at version 6 (was 5). It adds two events and no request: preferred_buffer_scale and preferred_buffer_transform, sent by Smithay's send_surface_state only when the value changes, at most once a surface a change.
  - Every surface is told its scale at its creation and at each commit (scale.rs tell_scale): a lookup and a compare under the surface's state lock; nothing allocated, nothing sent unless it changed.
  - wp_fractional_scale_v1: unchanged global; one object a surface (Smithay posts fractional_scale_exists on a second); its preferred_scale is now sent again when the output's scale or way changes.
  - wp_viewporter: unchanged; Smithay posts an error for zero or negative sizes (checked). A destination of 2,000,000,000 points is shown and the compositor stays up, through changes to 0.25 and 8 (checked); every sum with a window's geometry goes through shape.rs's sane_rect (65536).
  - A buffer whose size its buffer scale does not divide (151x101 at 2): accepted, drawn, no error (checked). A buffer scale of 0 or below: Smithay's protocol error (checked).
  - Enlarging: at whole scales the nearest filter, at others linear; no client input chooses it.
  - The live re-layout runs only on the control socket's set_scale. Its cost is one pass over windows, layers and surfaces; each toplevel's configure goes through mode.rs's configure, so a client that never acknowledges holds at most 64 outstanding and one owed.
  - The shrink way's picture depends only on the screen's size and the scale, never on a client. It applies only above 1, and only up to 16384 pixels a side and 64 million pixels (256 MB); past that the scene is composed the exact way and set_scale refuses the way (unit test shrink_bounded). At scale 8 on a 4K output the scale is whole, so there is no picture; at 7.5 it is 4096x2304 (38 MB). The largest on 4K is just above 1: 7618x4286 (131 MB). An 8K screen just above 1 would need 15234x8570: refused.
  - What a client can make the shrink way do: any commit that draws a frame redraws the whole picture at 2 (it keeps no damage of its own yet), paced by the refresh. That is more work a frame than the exact way's damage-limited frames, bounded by the frame rate.
  - An output with no mode or size: the default scale is 1; the shrink way finds no output size and composes the exact way.
  - Control requests: scale and set_scale answer whenever --control is on, without ROUGE_COMPOSITOR_TEST_INPUT. Who may connect: the socket is made in XDG_RUNTIME_DIR (the user's own folder, 0700) with mode 0600 from the start (umask 0177 while it is bound), so only processes of the same user (and root) can open it. There is no further check of the peer's credentials. The socket is off unless --control is given (the session's unit gives it on development images only).
- 2026-12-21T06:19Z Correction to the last entry's final sentence: the test image's session (os/files/test-session/leader) starts the compositor with --control always, so on that image any process of the user can call set_scale. The product image does not carry the compositor yet (base.yml refuses it, T240).
  - That leader passes --scale only from a choice file; with none, the compositor now takes the default from the screen's density (was 1), so the Apple Silicon laptop's first session starts at 2.
- 2026-12-21T06:33Z Stage 2 on the remote build machine at 15e9703f: scale_ways passes with both renderers (a fix on the way: the shrink way's picture was drawn from its top-left quarter until its source was given whole).
  - The same checks against the stage-1 compositor (1def0bfb, new probe): 48 fail. Already passing there, kept as coverage: two fractional windows side by side at 1.5 meet with no gap or blend, and the frame's line at 1.5 (stage 1 already composed --scale 1.5 the exact way).
  - Measured (scale_cost; one whole frame, two windows, one framed; build machine, no GPU):
  - GLES on llvmpipe: 2560x1600 at 1.6, exact 5.4 ms against shrink 12.4 ms; 3840x2160 at 1.5, exact 7.1 ms against shrink 20.6 ms.
  - pixman: 2560x1600, exact 4.6 ms against shrink 34.0 ms; 4K, exact 4.5 ms against shrink 68.2 ms.
  - Memory: the composed picture is 3200x2000 (26 MB) and 5120x2880 (59 MB), besides the screen's buffers; clients' buffers are drawn at 2 (1.56x and 1.78x the pixels).
  - Not measured: a real GPU's time, and power. The workflow run of 15e9703f is 50742896786.
- 2026-12-21T06:40Z checked: The compositor runs at 1.25, 1.5 and 1.75 in both ways, switched without a restart
- 2026-12-21T06:40Z checked: Checks: a window's pixels one for one in the exact way; no gap or blur between neighbors at 1.5
- 2026-12-21T06:40Z Stage 2 green on the desktop workflow: run 50742896786 at 15e9703f (build, unit tests, clippy, the whole headless check with scales, scale_ways and scale_cost, both renderers). Done-when items 1 and 2 checked; item 3 is the owner's.
  - The hosted runner's measurements (4 cores, no GPU): GLES on llvmpipe, 2560x1600 at 1.6 exact 14.0 ms against shrink 49.6 ms, 4K at 1.5 exact 22.1 ms against shrink 96.2 ms; pixman 7.9 against 73.9 ms, and 7.3 against 159.5 ms.
- 2026-12-21T07:02Z Outside reading of the branch done (both harnesses, started from an empty folder outside the repository; answers kept under build/t292/reading).
  - The first reader gave 15 faults of drawing, arithmetic and order and said it had not looked for ways in. The second gave 17.
  - The two that matter most are in the shrink way: it threw away the inner pass's element states, so every visible app fell to one frame callback a second and got no presentation feedback; and any commit, even with no damage, redrew the whole picture.
  - Also real: a live change missed cursor and drag surfaces, sent configures before the new scale, left a move in flight, could place a window outside the output, and took a moved window for an untouched one.
  - Rulings given to the agent: eleven to fix before landing, seven small ones in the same round, two questions to answer with a check. Each check is written first and seen to fail.
- 2026-12-21T07:02Z Outside reading back with the coordinator's rulings: eleven to fix before landing, seven small ones, two questions to answer. Working through them, each with its check first. No merge of main until the coordinator says.
- 2026-12-21T07:30Z Outside reading, the fixes (not yet pushed): the checks of step scale_review, seen failing at b88b97ab (38 failures on both renderers, only the exact-way baselines passing), all pass with the fixes on the remote machine:
  - 1, the shrink way's inner states kept and merged with the outer pass's: a client paced by frame callbacks at 1.5 shrink got 5 callbacks, 0 presented in 4 s at head; now 30, 30 presented in 0.55 s, as in the exact way.
  - 2, the shrink way's picture, its damage tracker (age) and its element id and commit counter kept between frames; pixman draws into memory kept by the compositor, not an image made per frame: 20 commits with nothing new drew 1 frame at head, 0 now.
  - 3, a surface told its scale when it becomes the cursor and when a drag takes it as its icon, and the drag's icon visited at a change: cursor told buffer 0 at head, 2 now; drag icon told 2 then 2 at head, 2 then 1 now. A surface with no role is told at its commit (doc).
  - 4, at a change: every surface told before any configure, bounds set before the layers pass: order configure-scale-scale at head, scale-scale-configure now; a maximized window configured twice at head, once now.
  - 5, a held move or resize ended before anything moves: the window followed a later motion to (0,25) at head; stays at (216,162) now.
  - 6, the cascade clamped to the usable area (fresh start too); untouched windows through the reach clamp; untouched is a flag (the person's move or resize, or a client's change of size), not a comparison of places; the bar the current one, counted from when it is asked: 5 of 6 windows off a 160x100 output at head, none now; a moved window back at the cascade after 2-1-2 at head, where moved now; a window decorated after placement at y 2 at head, at its bar (28) as a fresh start now.
  - 7, keep_proportion on the usable area, the fraction clamped to 0..1, an overhang kept as an offset: x 1240 at head, 100 now.
  - 9 and 10, the shrink way bounded by the renderer's GL_MAX_TEXTURE_SIZE (pixman: none) at set_scale and at the start (what is kept is what is in force, with way_note); a picture that cannot be made when drawing makes the way exact for real, surfaces told, once. Test request test_max_texture (test input only).
  - 11, popups dismissed at a change.
  - 16, the pointer clamped to just inside the far edges: at head the report had no pointer; now (159.875, 99.875) from device pixel (1279,799) at 1 to 8.
  - 18, a framed popup's place rounded once (render_loc computed from the sum): first column at the pixel of its place at 1.375 on both renderers.
  - 8, 12 to 15: unit tests (review_nudge_and_bounds, shrink_bounded) failed at head, pass now: shrink_size None for a zero side, in whole 120ths (2688 and 2800 at 1.4 exact); nudge from the value asked, ties to the lower, within 8% over a brute force of sizes; to_120 range checked before rounding; default_for the same for a rotated panel. nudge over the control socket with no mode is an error.
- 2026-12-21T07:30Z The two questions of the reading:
  - (a) The output's size in points rounds up (Smithay's Space::output_geometry: 1920 at 361/120 is 639 points). Checked: in the shrink way at 361/120 a fullscreen window reaches column 1919 and row 1079 (scale_review, review a).
  - But Smithay's layer map (LayerMap::arrange) rounds the same size to the nearest (638), so a background layer anchored to all edges leaves a strip of 1 to 3 pixels at the right in both ways at such a scale (seen at head and now; the check prints it as NOTE). Not ours to change here: a fix of the layer map's size (or arranging on our own size) is a follow-up.
  - (b) Yes. On the real backend the DRM compositor's damage tracker is made from the output itself (OutputModeSource::Auto), which reads the output's scale at every frame; and a change calls reset_buffers, so the next frame is drawn in full. Read in the code; not seen on a real screen.
- 2026-12-21T07:51Z The whole check on the remote machine with every fix: 895 passes, 0 failures on both renderers; clippy -D warnings clean; 15 unit tests pass. Review 18 rechecked at b88b97ab with the corrected expectation (the probe's popup is centred on its anchor): first red column 97 against 96 there, 96 now.
  - Found on the way: with the windows now placed with their bar, scale_ways' frame line at 5/3 showed 1 pixel, not 2. A bar piece was asked at its size rounded (47 pixels for 28 points) and squeezed into its place, which covers 46 or 47 pixels as the window's own pixels are placed (rounded at each edge): the 2-pixel line blended into 1. Fixed in decorations.rs: pieces asked rounded up and read one for one, the pixel less left out of the source on the side away from the line. Was hidden at b88b97ab by where the window happened to be.
  - Remeasured the cost table (scale_cost, remote machine, a whole frame p50): GLES 2560x1600 at 1.6 exact 5.1 ms, shrink 10.3 ms (12.4 before); 3840x2160 at 1.5 exact 7.0, shrink 17.8 (20.6 before). pixman 4.9 against 34.3 ms, 4.7 against 67.2 ms (34.0 and 68.2 before). Whole frames as before; what the review's fix 2 saves is the frames where nothing changed, which now draw nothing (review 2).
- 2026-12-21T07:51Z First reader's finding 11 / ruling 18 (a framed popup rounded twice): fixed here in a few lines (window_framed sums the popup's place in points and rounds once); nothing logged on T303.
- 2026-12-21T08:10Z Pushed d7f451ed to kit/t292-scale (signed; the round's fixes, checks and docs). desktop run 50754806535: success (build, unit tests, clippy, the whole headless check, 0 failed).
  - Its scale_cost (CI runner, whole frame p50): GLES 2560x1600 at 1.6 exact 15.2 ms, shrink 43.0 (49.6 at stage 2); 3840x2160 at 1.5 exact 23.9, shrink 82.2 (96.2). pixman 11.1 against 94.9 ms (73.9 at stage 2), 10.0 against 185.2 (159.5). The remote machine gave pixman the same as before (34.3 and 67.2 against 34.0 and 68.2), so the pixman difference on CI is read as the runner, not the change; a whole frame is drawn the same way as before.
  - Not merged main, as asked: waiting for the coordinator's word after the window-behaviors branch lands.
- 2026-12-21T08:10Z The fix round d7f451ed read by the coordinator (run 50754806535 green; each fix with its check seen failing first, by the agent's log). The second reader takes one short pass on the shrink path only (the kept picture, the merged states, the renderer's limit, and the one unsafe block over memory the compositor keeps). The branch lands after the window-behaviors branch, which touches the same files. A follow-up to place: the layer map rounds an output's size to the nearest where the output rounds up, leaving a strip of 1 to 3 pixels beside a background layer at scales that do not divide.
- 2026-12-21T08:17Z The second reader's short pass on the shrink path (answer under build/t292/reading). The three fixes hold in the frame path. Real and to fix: the unsafe block over the kept pixels is not sound as written (the pointer is taken from a Box that is then borrowed again, and nothing ties the returned texture's life to the cache's), the allocation aborts instead of falling back, two paths outside a frame (a picture request, the bench) drop the failure, and two small ones. It also found, in code already on main, that a client's cursor tree can overflow the size check (passing the 256 px limit in the release profile): fixed in this round since the file is held here. Rulings sent; last outside pass on this branch.
- 2026-12-21T08:37Z The second reader's pass on the shrink path (rulings 1 to 4), checks first, seen failing at d7f451ed (scale_review's p2 checks): fixed; all pass on the remote machine (905 passes, 0 failures on both renderers before the merge of main).
  - 1, the pixman unsafe: no way without it at our Smithay pin. Its renderer binds a pixman Image but takes a texture only by consuming one (PixmanTexture::from), and has no Bind for a texture; a copy through update_memory would need the target's pixels as a slice, which is unsafe too, or a third copy of the picture. So the block stays, as ruled: the pixels are an allocation the cache owns through a raw pointer (std::alloc, zeroed, freed in Drop; no reference to them formed), compose_pixman is an unsafe fn with its contract in its doc and a SAFETY line at each of its four callers, the two images never alive together, and the allocation fallible (a null allocation goes to shrink_failed). No check can show the aliasing; it is by reading.
  - 2, the check's timing (bench) and the screen's picture follow a failed picture into shrink_failed; the timing stops at the first failure and resets the age and the cache on every path. Bench over the limit answered its times and stayed shrink at head; now refused, the way exact with its note, the client told 180. The screen's picture (picture() on the real backend) is by reading: no headless check reaches it.
  - 3, shrink_failed no longer schedules a frame; the caller does, only when its own frame passed, so frame_failed's backoff stands (by reading). set_scale of the same scale with no way: kept exact and its note (at head: the note erased).
  - 4, a cursor's hotspot and every subsurface offset within 4 x CURSOR_MAX, sums in i64, sizes through sane_rect, else the default arrow. At our pin Smithay's Point and Rectangle sums saturate (geometry.rs), so neither input panicked at head: the subsurfaces 3,000,000,000 points apart were already refused (width saturated past 256), and the hotspot at i32::MIN drew the cursor off-screen with no arrow (seen failing); both show the arrow now, the compositor up, checked profile.
- 2026-12-21T08:37Z The answers asked:
  - (a) Yes. The frame's pieces (bar, shadow, corners) are asked each frame at draw_scale(), their keys carrying the scale in 120ths (frames.rs, decorations.rs), so after shrink_failed or set_way the next frame asks them at the new scale. Checked (p2-a): in the shrink way at 1.5, the picture forced over the limit, the bar's 1 pt line is 2 pixels of its colour, unbroken (the exact way's; the shrink way would give 1.5, blended).
  - (b) No, by reading. The GL context and the renderer are made once, at start (udev.rs), and never again: a session pause and resume keeps them (the DRM device activated again, the screen's buffers reset); nothing handles a GPU reset or a lost context, for any texture. What resets the picture: a change of size or scale (prepare: new target, tracker, element), the exact way or a failure (clear), a change of scale or way (redraw_all: age 0); and now a resume (age 0, one line), so the first frame back draws it whole as the screen's buffers are.
  - (c) Fixed, one line: a failed headless pass sets age 0, so the next draws whole. No check: the injected failure never calls the damage tracker, so the old age did not show in a picture.
- 2026-12-21T09:02Z Merged main (ff09b7a5, with the window-behaviors branch) once, after this round's fixes; pushed dc6af8c2 (signed).
  - Where place() met the cascade bookkeeping: main's fits/does-not-fit split kept as it is (first_fit, place_area, FIT_MARGIN); around it, a step only for a window that fits, place_again (scale, decoration) at its step while it fits and through place() otherwise, never asking another size; placed_size the fitted size when one is asked, and a window not counted as resized by its client while that fitted size is pending. bar_of counts a bar just asked (frame_asked), as the decoration's re-place needs.
  - The probe: main's and this branch's fields and commands kept; duplicate data-device dispatches removed (main's kept).
  - Merged tree on the remote machine: build, 18 unit tests, clippy -D warnings, the whole headless check 1005 passes, 0 failures on both renderers; then the committed merge's placement and scale steps again (203 passes, 0 failures).
  - Main moved since (86c74d7d, the spinner drawn by the painter, in the compositor); it merges into dc6af8c2 without conflict (git merge-tree). Not merged, as one merge was asked.
- 2026-12-21T09:40Z dc6af8c2's desktop run 50765731606 failed once on one GLES check of main's stuck step (S1, pass 2 fault 1): the popup was refused at its creation ('ok done 1'), before its client was made stuck. The same tree passed that step 3 of 3 on the remote machine (GLES), and the re-run of the failed job (attempt 2) passed. Read as intermittent in that check, not in this branch; the compositor's log does not reach the CI output, so the refusal's reason was not seen.
  - Then the coordinator asked for main at 2f9b9209 or later (T303): merged a06b80c6 (7b313021). Conflicts: decoration_changed (main's new shape kept: it returns whether a configure went, and fits modes of windows not yet shown; the untouched window's re-place fitted inside it) and the check's step list (both kept).
- 2026-12-21T09:49Z Merged tree 7b313021 (main a06b80c6 with this branch) on the remote machine: build, 18 unit tests, clippy -D warnings, the whole headless check 1045 passes, 0 failures on both renderers. Pushed 7b313021.
- 2026-12-21T10:24Z 7b313021's desktop run 50773801342 failed on the same GLES check (S1, pass 2 fault 1, the popup refused at creation): twice in three CI runs of this branch, so it is not ignored.
  - Cause read from the code: the check gives a click through the control socket, then at once asks the probe for a popup grab on its last serial. The control answer is written while the compositor handles the request, but the click's events reach the client only at its next flush, so a probe on a loaded runner can take an older serial, and the compositor rightly refuses the grab.
  - Fix in the probe (6a0b0542): a roundtrip before a popup grab takes its serial. Not reproduced on the remote machine, so the fix is shown only by the CI runs that follow.
  - Merged main c1751eff (bac858f4, the first click) as 9204b421: the step list conflicted; the probe then had two 'order' commands (clippy: unreachable pattern, and my order check failed), so mine is now 'scale-order'.
- 2026-12-21T10:44Z 6a0b0542 (main c1751eff merged, with the probe fixes) on the remote machine: 18 unit tests, clippy -D warnings, the whole headless check 1065 passes, 0 failures on both renderers; the stuck and popup grab steps 3 more times on GLES, all passing. Pushed 6a0b0542.
- 2026-12-21T11:04Z 6a0b0542's desktop run 50783119067 passed (build, unit tests, clippy, the whole headless check on both renderers, the stuck step's popup grab included).
- 2026-12-21T11:06Z Head 6a0b0542, desktop run 50783119067 green (the GLES stuck check included); it merges onto main without conflict. Before it lands: the change adds client-reachable code (buffer and cursor scales, viewports, a raw allocation behind the shrink picture), so by the rule for anything a local process can reach, its source diff (2,182 lines, the project's name and ids removed, started from an empty folder outside the repository) is with both outside reviewers since 11:06Z. The wait has an end (50 minutes). Findings are fixed test-first; if none block, it lands as it is.
- 2026-12-21T11:06Z The coordinator read run 50783119067 (green) and sent the source diff to both outside reviewers (up to 50 minutes). No push meanwhile; waiting for their findings.
- 2026-12-21T11:19Z Outside review of 6a0b0542 done (both answers kept under build/t292/review/; the scratch folder is emptied).
  - One reviewer gave six faults of function and declined the hostile-client reading (not worked around); the other did that reading and the unsafe code.
  - The unsafe allocation and the pixman image hold on every path both could see; what remains is Smithay's own contract not to keep the texture.
  - Ruled for this round, test-first, one push: four robustness items (an i32 overflow and a clamp that can panic in the bar's span; cursor surface trees walked without a limit; the shrink sizes bound their own inputs; a legal scale that makes the logical output enormous) and five faults of function (one calculation for the shrink picture's size; a popup grab ended at a scale change; popups told the new scale; a maximized window not marked as resized by hand; a pending fitted size not overwritten).
  - Left for a follow-up task after landing: one-pixel seams between neighbours in the exact way at fractional scales, and two lesser sampling points.
  - One finding was false (the protocols are registered).
- 2026-12-21T11:19Z Outside review of 6a0b0542 back. The coordinator's rulings for this round: A1 to A4 (what a client can do: the bar piece's span, a cap on cursor and drag icon trees, shrink_sizes bounding its own inputs, a bound on the logical size) and B1 to B5 (one calculation for the shrink picture's size, popup grabs at a scale change, popups in each_surface, untouched and modes, place_again and a pending fit). Each with its check first. C1 and C2 are a follow-up task.
- 2026-12-21T11:38Z Checks for this round written and committed locally (40895245), fixes written. The remote machine's two slots are busy: my runs queue there since 11:29 UTC (waiting on other work, not mine). The coordinator asked for one push at the end, so the CI workflow is not used to see the checks fail; I wait for a slot.
- 2026-12-21T11:50Z This round's checks at the checks-only state (40895245), on the remote machine, both renderers:
  - fail as they should: A1 (the unit test panics), A2 (the client's cursor drawn: a 101-surface tree), A4 (0.25 on a 4K screen taken, 15360x8640 points), B1 (2688x1512 at 1.4, limit 3840: admitted, then 'failed when drawing'), B2 (both grabs still held after the change of scale, the keyboard on the popup), B4 (untouched true, then false after a maximize across a change of scale).
  - B3 passes before any change: not a fault at our pin. Smithay's with_surfaces of a window and of a layer surface walks their popups (desktop/wayland/window.rs and layer.rs). The check is kept as a guard; no change to each_surface for it.
  - B5's first form did not hold the fit pending: the fit clears when its configure is acknowledged, and the probe acknowledges at once. Rewritten with the probe holding its acknowledgements, as the first-place check does; being run before the fix now.
  - Fixes committed (e0d4b348, 41aa8fd4), not pushed.
- 2026-12-21T12:11Z Fixed head 41aa8fd4 on the remote machine: build, 21 unit tests, clippy -D warnings clean, the whole check 1076 passes; every p3 check passes but B5.
  - B5: the decoration request makes first_fit count the bar again (856 high), while the configure the client acknowledges carries the fit first sent (884); the size recorded was not the one the client takes.
  - Fix (6c0136b5): a window placed again while its fit is pending keeps the fit pending (WinData.fit) as its placed size. Running everything again on it now.
- 2026-12-21T12:49Z Fixed head 6c0136b5 (a checked upload: the patch's sha256 compared on the remote machine before it is applied), both renderers:
  - every p3 check passes, B5 included; the whole check 1079 passes, no failure; 21 unit tests; clippy -D warnings clean; stuck, popup_grabs and first_place twice more, all green.
  - An earlier run had applied a stale patch: two runs uploading at once shared one file. The runner now uploads each run to its own file and checks the sum; the earlier runs printed their applied commit and stand.
  - main had moved (T329's shadows, f2016807): merged as 261a8bde. Two conflicts, both test requests added side by side (control.rs; the list of steps). TestShadow now asks at draw_scale, the scale the frame asks its shadow at in either way. Running the whole check on the merge now.
- 2026-12-21T13:06Z The merge 261a8bde on the remote machine, both renderers: the whole check 1091 passes (28 of them main's shadow checks), no failure; 21 unit tests; clippy clean.
  - Pushed kit/t292-scale at 261a8bde, this round's one push; desktop run 50806966383 started.
- 2026-12-21T13:19Z T312 (cursors, 3b40a7a0) landed on main just after the push. Merged as faa14c16; done myself, as it was a few lines.
  - git put main's cursor hunk into this branch's cursor helper on its own. cursor_prepare asks at draw_scale, the scale the helper draws at in both ways, so it needed no change.
  - Two conflicts: the probe's imports and the list of steps, both sides kept.
  - Running the whole check on it (cursors included) on the remote machine; it will be pushed when green.
- 2026-12-21T13:25Z desktop run 50806966383 on 261a8bde: green (build, unit tests, clippy, the headless check on both renderers), 18 minutes.
- 2026-12-21T13:37Z The cursor merge faa14c16 on the remote machine: 1146 passes, 22 unit tests, clippy clean, and one check that failed on both renderers, stage 1's pointer at 2.
  - The picture is right: since T312 a painter in that step draws our cursor, its hot spot (the stand-in's white pixel) exactly at the pointer, two pixels a point. The check still expected the built-in arrow's black tip.
  - The check now expects our cursor (git log: the next commit). The built-in arrow without a painter is still checked by p3-A2 and by the cursors step. Running the scale and cursor steps on it.
- 2026-12-21T13:44Z a939ea4d on the remote machine: the scale, cursor, way and review steps green on both renderers (239 checks), the pointer at 2 included. Pushed kit/t292-scale at a939ea4d (merges main c8c89a75 with T312's cursors); desktop run 50814006237.
- 2026-12-21T14:04Z desktop run 50814006237 on a939ea4d: green, 19 minutes. This round is ready for the coordinator: A1, A2, A3, A4, B1, B2, B4 and B5 fixed, each with its check seen failing first; B3 not a fault at our pin.
- 2026-12-21T14:04Z Reported the round to the coordinator. Head a939ea4d, desktop run 50814006237 green.
  - Not fixed, per the round's scope: new_fractional_scale tells a new fractional-scale object the output's scale and not the scale composed at. In the shrink way, an object made after the switch hears 1.5 instead of 2 until the next change. Proposed for the follow-up.
  - The default on common screens: 2 on the Mac variant's panels (if the connector reports a size), 2 on a 27-inch 4K, 1 on 1080p screens. None is fractional while the default keeps to whole steps.
- 2026-12-21T14:05Z Landed on main as 23d8fd09 (branch head a939ea4d; desktop run 50814006237 green, as was 50806966383 on the push before it). The nine items of the outside review: seven fixed with a check seen to fail first on both renderers, A1 fixed though no client can reach it, B3 not a fault at our Smithay pin (its check stays as a guard). The merge of the cursors (T312) is in it: the cursor is asked at the scale it is drawn at.
  - What the default gives today, in whole steps (1, 2, 3): the Mac laptops' built-in panels 2 (if the connector reports a physical size; 1 without, not yet seen on the Mac variant), a 27-inch 4K screen 2, 1080p screens 1, a 15.6-inch 1080p laptop 1.
  - Left: C1, C2 and one sibling as a follow-up task; the owner's comparison of the two ways on a real screen.
- 2026-12-21T14:06Z Landed on main by the coordinator (23d8fd09, from a939ea4d). Sent the coordinator the follow-up items (C1, C2 and the new fractional object's scale) and how to compare the two ways on the TEST image:
  - rouge-session start dev --scale 1.5;
  - then set_scale with way shrink or exact through dev's control socket.
  - Not confirmed: that python3 is on the TEST image at run time, which the request's one-liner uses.
- 2026-12-21T14:07Z The follow-up is T352: the exact way's seams, the filter chosen for each surface, the bar piece's span, the scale told to a window opened after a switch to the shrink way, and a plain way for the owner to switch scale and way on the play image. The owner's comparison waits for it, so that neither way is judged on a fault.
- 2026-12-21T23:56Z Seen on real hardware by the Mac coordinator, 2026-12-21, pictures read by the kit coordinator: on an M1 laptop's own panel (2560 by 1600, 227 pixels an inch) the scale picked from the panel's size is 2; rouge-session scale dev 1.5 exact, then shrink, then default: no error in the journal, no seam, text and borders clean in both ways. This is the first run of the filter change on a real display path (the buffers are made again there), which no check covered.
- 2026-12-22T01:36Z asked: Display scale between 1 and 2: both ways run on the laptop, and the last open item is yours, the comparison on a real screen. You said (2026-12-21): "we'll also do a test with a full 2x scale that we scale down. I haven't fully decided." To compare, on the laptop, in a terminal of the play session: - `rouge-session scale dev 1.5 exact`: every app draws at 1.5 itself - `rouge-session scale dev 1.5 shrink`: every app draws at 2 and the picture is scaled down, as macOS does - `rouge-session scale dev default`: back to the panel's own scale Things worth looking at in each: small text, one-pixel lines and separators, window edges side by side, and how it feels to drag a window. Known today, so that neither way is judged on it: windows have square corners on the laptop (being fixed, T377). (1: Exact: apps draw at the fractional scale; 2: Shrink: draw at 2, scale the picture down; 3: Keep both, with a switch in Settings; 4: Not compared yet; ask me again later)
- 2026-12-22T13:42Z answered: option 1 (Exact: apps draw at the fractional scale); It's honestly very close. Let's do exact for now. I might do more tests with different displays in the future, so maybe keep it fairly easy to switch. No need to expose in settings though.
- 2026-12-22T13:43Z checked: The owner has compared both on a real screen
- 2026-12-22T13:43Z done

## Result

The owner compared both ways on a real screen and chose, 2026-12-22: "Exact: apps draw at the fractional scale; It's honestly very close. Let's do exact for now. I might do more tests with different displays in the future, so maybe keep it fairly easy to switch. No need to expose in settings though."

Exact drawing is the one used; it already was the compositor's default, so nothing changes in what runs.

Drawing at 2 and shrinking stays behind the compositor's switch and the session tool's command, with its checks, for later comparisons. The choice is not shown in Settings.

Recorded as a refinement of D208 (1c5e720f).
