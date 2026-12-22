---
id: T530
title: Blur behind a window: the compositor's part of the material
status: in-progress
owner: t530-blur
area: kit
created: 2026-12-22
updated: 2026-12-22T21:11Z
---

## Goal

The owner settled one material for menus, bars, sidebars, window chrome, the menu bar and the dock (D226, task T061).

Inside a window, the material blurs what the window itself draws behind it. A real window's frame cannot show the wallpaper or the windows behind it: that picture belongs to the compositor, and nothing in ours blurs behind a window yet. Until it does, a window's own chrome draws the material's opaque form.

This task is the compositor's part and the framework's request for it (Q96): how a window marks the region that wants blur, what the compositor draws there on the gpu and on the cpu renderer, and what it costs per frame while a window moves.

## Done when

- [ ] A written design: the request a window makes, existing Wayland protocols considered, the cost measured on both renderers, what a machine without a gpu shows
- [ ] The owner has seen a real window whose chrome shows the wallpaper through, and said whether it is right
- [ ] Built and checked in the compositor's workflow, with both outside readers on anything a client can newly ask

## Log

- 2026-12-22T15:44Z The owner, 2026-12-22T15:41Z, in T061's thread: "The material, opaque. But we need the blur asap, so let's prioritize that." Moved to the front of the plan; an agent starts on it now: a short design, a first build the owner can see, then the checks.
- 2026-12-22T15:46Z assigned: t530-blur
- 2026-12-22T15:46Z started
- 2026-12-22T15:56Z Design written: desktop/compositor/docs/proposals/blur-behind.md, with the draft protocol protocols/rouge-material-v1.xml (commit 9a7bb645 on kit/t530-blur-behind).
  - Proposal: our own rouge_material_v1 (per wl_surface, up to 16 rounded rectangles, a state event saying whether the blur is drawn) for our apps; ext-background-effect-v1 offered too, from Smithay's code at our pin, for other toolkits.
  - The look stays the compositor's constants (30 pt as a standard deviation, saturation 2.4); the tint is the client's pixels.
  - GLES: dual filter (five halvings give a standard deviation of about 31 px, six about 62, fitted on the impulse response). Pixman: a real blur on shrunk pictures, to be measured before it is settled.
  - Sent to the coordinator for a ruling; work goes on with the blur in the compositor.
- 2026-12-22T15:57Z The design's summary read and ruled on by the coordinator (commit 9a7bb645 on the work branch): a request of our own first, per surface, up to 16 rounded rectangles, look constants the compositor's; the public background-effect protocol for other toolkits as a second stage; the result must match the in-window material as pictures; the CPU renderer's answer after its numbers; the framework's half needs a small renderer accessor and one internal prop of the core, nothing new for a developer, built after the material (T061) is on main.
- 2026-12-22T15:58Z The coordinator's rulings on the design (agentcom, 15:57Z):
  - Ours first: rouge_material_v1 is stage 1, what the owner's first look needs. ext-background-effect-v1 is stage 2, a separate commit after stage 1 is seen, behind the same internals and caps. The old blur protocol is not offered. Claims about other desktops stay only with a public source, else no versions.
  - The look as proposed, with a requirement: the compositor's blur must match the in-window material (the renderer's bg-material + backdrop-material) as pictures within a stated tolerance, at scale 1 and 2; a picture now, a check later.
  - The doc adds: a surface fully transparent over its material (drawn, the bounded cost), and how 'seen' is computed (the compositor's own stacking).
  - Pixman: numbers first; --material off is fine. If the real blur cannot hold a frame while a window moves, prefer a blur frozen during the move over a wallpaper-only blur, each shown in a picture first.
  - Framework: a renderer patch proposed (an accessor only); one internal core prop and one platform state, names proposed in the doc for a ruling, built only after T061 is on main.
  - Order: the GLES blur and its pictures, the pixman numbers, then the framework half.
- 2026-12-22T16:17Z First draft of the blur committed (7b02dd44, [skip ci]): material.rs (the protocol), blur.rs (dual filter + saturation on OpenGL ES, a CPU blur for pixman), materials placed behind their surfaces in the scene, a control request, the probe client's commands. Building on the remote machine.
- 2026-12-22T16:22Z Ruling 8a answered and confirmed: the material stays per wl_surface; the renderer accessor is written as kit/patches/rune/proposed/wayland-surface.patch (rune::wayland_surface(), beside wayland_toplevel, against the pin cb0f6aa1).
  - Design doc updated with the rulings: stage 1 ours, stage 2 ext-background-effect; no version claims about other desktops; how 'seen' is computed; a transparent surface; pixman numbers first with the frozen-during-move alternative; the matching tolerance proposed; names proposed for the framework's half (isWindowMaterial, material:).
- 2026-12-22T16:34Z First remote build (20261222-161659-0f56, after the machine's outage): one error, the scene's element macro takes no path in its bound; fixed. One batched job started (20261222-163351-d924): build, unit tests, then test/material-look.py for pictures and timings on both renderers at scale 1 and 2.
- 2026-12-22T16:42Z Waiting on the remote machine's queue since 16:34Z for one batched job (20261222-163351-d924: build, unit tests, pictures and timings); the queue holds about ten jobs. Nothing else of B to do without its result.
- 2026-12-22T16:54Z Batched job 20261222-163351-d924 failed to compile: five errors (Smithay's GLES frame takes its program as an argument at our pin; an empty Weak has no default). Fixed; next job 20261222-165423-a3fe. Added a mode where a material is kept frozen while it moves and made again 150 ms after (set_material freeze), for the pixman pictures the coordinator asked to compare.
- 2026-12-22T17:08Z The blur works on both renderers (job 20261222-165423-a3fe: build clean, 4 unit tests pass, pictures drawn).
  - Measured on the remote build machine (software renderers; one 560x380 pt window of material over a busy window; 1280x800 pt):
  - OpenGL ES on llvmpipe, scale 1: full frame 2.6 ms without the material, 3.0 with it kept, 7.4 when blurred again; frames while dragging 8.4 median, 11.7 p95; one blur 3.0 to 3.5 ms; 3.0 MB held.
  - llvmpipe, scale 2: 5.5 / 6.0 / 17.2 ms; drag 15.0 median, 18.9 p95; one blur 8.6 to 8.9 ms; 12.2 MB.
  - pixman, scale 1: 0.5 / 0.5 / 3.8 ms; drag 3.7 median; one blur 3.2 ms; 2.5 MB.
  - pixman, scale 2: 2.8 / 2.7 / 15.2 ms; drag 14.7 median, 14.8 p95; one blur 12.1 ms; 10.0 MB.
  - Idle 1 s: no frame, no blur, on all four.
  - The background layer failed in that run (layer-shell is for shell processes only) and the test painter's shadows are flat black; fixed in the script, pictures again in 20261222-170820-e6cd.
- 2026-12-22T17:33Z Pictures of job 20261222-170820-e6cd showed a band inside the material window's edge: the window's shadow slices reach under its edge by its radius and were drawn over the material. Fixed: the material is drawn in front of its own shadow, and the shadow is left out of what it blurs. Measured again in that job (frozen mode too): pixman scale 2 drag 18.0 ms median while blurring, 3.4 ms frozen; llvmpipe scale 2 drag 15.4, frozen 10.5. Pictures again in 20261222-173344-32ba.
- 2026-12-22T17:43Z Job 20261222-173344-32ba: the band at the window's edge is gone (OpenGL ES, scale 1 and 2, light and dark, a drag, the frozen drag). The pixman scenes there had square corners: that job ran before the commit that gives them the painter's corner masks. Pictures again on the merge with main: 20261222-174257-449c.
- 2026-12-22T17:52Z Pictures ready for the coordinator (job 20261222-174728-ee54, 38 pictures from the compositor's own renderer): OpenGL ES and pixman, scale 1 and 2, light, dark and material off, a window over the background and over another window, a drag of six frames live and six frozen.
  - Build clean, 4 unit tests pass.
  - Measurements in the proposal, section 7:
  - pixman holds 60 Hz live at scale 1 (drag 4.3 ms median); at scale 2 not live (16.4 median, 17.0 p95), frozen while moving 4.4.
  - Proposal: pixman live at scale 1, frozen while moving when a blur took more than 4 ms.
  - A real GPU is not measured.
- 2026-12-22T17:53Z The compositor's blur behind a window draws, 2026-12-22: 38 pictures from the compositor's own renderer, on both painters (gpu and cpu), at scale 1 and 2, light and dark, with the material off for comparison, and frames of a window being dragged. The coordinator looked at five of them: a material window over a busy window and a busy background shows them as a soft wash, with clean rounded corners and its shadow behind it.
  - Measured by the agent on the shared remote machine (figures moved by up to a quarter between jobs): one blur 3 to 5 ms at scale 1 and 9 to 15 ms at scale 2; a blur that is kept costs about nothing; one second at rest draws no frame and blurs nothing; 2.5 to 3.1 MB a window at scale 1, 10 to 12 MB at scale 2. Dragging on the cpu painter: 4.3 ms a frame at scale 1, 16.4 ms at scale 2 live and 4.4 ms with the blur frozen while moving.
  - Ruled by the coordinator: on the cpu painter the blur is frozen during a move when a blur costs over 4 ms, chosen once when the move starts; the blur reaches what is beside the window, and the match with the in-window material is judged inside the blur's reach from the edge; the test window gets the product's frame shadow before the owner is shown a picture; the per-surface request goes to both outside readers.
  - Not verified: a real GPU, a slower processor, fractional scales.
- 2026-12-22T17:55Z Coordinator's rulings on the pictures (agentcom #2673): it is a real blur on both painters and scales, corners clean, the material in front of its shadow.
  - CPU painter: frozen while moving when the median of that window's last blurs is over 4 ms (a quarter of a 60 Hz frame, a named value), chosen once when a move starts and held until it ends; the refresh at the stop is the next frame, no fade. GPU painter always live.
  - The blur reaching beyond the window's edge is right and stays. The match with the in-window material is judged over the material's area inset by 30 pt, mean and worst channel difference with the bound argued; the edge band is shown and named, not judged. The in-window picture is a kit canvas entry written from main once T061 lands, on the framework-half branch.
  - Before the owner sees pictures: the test window gets the product's frame shadow (T155's values, straight down), and one pair at scale 1.5.
  - The outside readers: protocol XML, handler, limits and a hostile client's cost bound, with a prompt naming nothing of ours; the coordinator starts them.
  - Checks now: picture checks (light, dark, off, both painters, scale 1 and 2), the idle line, the hostile-client bound, and one blur's time at scale 2 on pixman recorded, not judged.
- 2026-12-22T18:02Z Since the rulings:
  - pixman's move rule as ruled: FREEZE_OVER_MS = 4, chosen once a move starts from the median of the window's last five blurs, held while the pointer grab holds, the refresh asked at the grab's end; OpenGL ES always live.
  - The test painter draws the design's window shadow (0 18 41 black 42% active, 0 7 17 24% inactive) for the pictures.
  - A bound found while writing the outside readers' brief: many stacked translucent materials could cost one full-output blur each a frame, and their kept pictures could grow without bound. Now bounded over all clients: two outputs' worth of area blurred a frame (AREA_OUTPUTS; past it the old picture is kept, owed, served first next frame) and four outputs' worth of kept pixels (KEPT_OUTPUTS).
  - Asked the coordinator: the names for the framework half, landing the renderer accessor patch, the branch.
- 2026-12-22T18:02Z Ruled by the coordinator, 2026-12-22: the prop is isWindowMaterial and the style variant is translucent: (it states the condition: the compositor draws what is behind this window). The renderer's accessor to its Wayland surface goes to the fork as its own small pin, covering a window, a shell piece's surface and a popup if its shape is ready, so that the blur's app half, the menus that leave their window (T535) and the bar's center (T555) all build on one pin move. The agent bounded the blur over all clients: two outputs' worth of blurred area a frame and four of kept pixels.
- 2026-12-22T18:02Z Coordinator's answers (#2694):
  - Names: the prop isWindowMaterial; the variant translucent: (not material:), at the rank of dark: and inactive:. Both into kit/docs/changes.md as New when the framework half lands, and the component style notes.
  - The renderer accessor goes to the fork now as its own pin: one patch (window, shell piece layer surface, popup if ready within the hour), compiled at the pin and run on the remote through the parts that touch windows and shell pieces, with its note; the fork's commit message names nothing of ours. Then branch kit/pin-m from main.
  - The framework half on kit/t530-material-app from kit/t530-blur-behind. The compositor half lands first, after the readers.
  - The readers' brief keeps the owed rule with its starvation case.
- 2026-12-22T18:19Z Run 20261222-180427-d833 (8c1d7029: the move rule, the frame bound, the design's shadow, scales 1, 2, 1.5): build clean, 4 unit tests pass, 39 pictures.
  - pixman's rule chose frozen at 1.5 and 2, live at 1 (auto_choice), as FREEZE_OVER_MS says.
  - A frozen drag at pixman scale 2 drew frames as slow as the live one (median 17 ms): the look script now counts frames, blurs and motion per drag to find why.
  - Then: owed blurs served oldest first (no starving); a material past the pictures' bound waits without asking frames (found writing the checks: before, it could keep the compositor drawing every frame).
  - Framework half written on kit/t530-material-app (8e747af0): isWindowMaterial, translucent:, the backend's material.rs, the frame's chrome bg-chrome translucent:bg-material, changes.md and protocol.md entries.
  - Checks: step materials in headless-check.py (light, dark, off at scale 1 and 2, pending, corners, popup, six protocol errors, client gone, idle line, the bound with 8 materials, pixman's one-blur time as a NOTE).
  - Job 20261222-181915-1fa3 submitted: compositor build, clippy, units, the materials step, the look's drag counts, then the renderer with the accessor patch and the window and shell parts.
- 2026-12-22T18:23Z Pictures with the product's window shadow, at scales 1, 1.5 and 2, light, dark and off, on both painters, are in the agent's worktree (37 pictures). The coordinator looked at three. One flaw, on the cpu painter at 1.5 only: a small light square at each corner of a dark material, from the painter's resampled corner pieces; left out of this work as T563, since the corner is already soft there without the material. Open: the cpu painter's frozen drag at scale 2 drew frames as slowly as the live one (median 17 ms); the agent's next job says whether the move was frozen at all.
  - Since the first pictures: owed blurs are served oldest first, a material past the bound waits without asking for frames, a picture check step is written, and the app's half exists on its own branch (the prop, the translucent: variant, the frame's chrome).
- 2026-12-22T18:24Z Job 20261222-181915-1fa3 failed at clippy (-D warnings): eight findings in my code (too many arguments on window_framed, needless borrows of the shaders, a float's precision, two in the request's parsing). Fixed; the materials step now also judges the window's corner band at 1, 2 and 1.5 (recorded, not judged, on pixman at 1.5: T563). Resubmitted as 20261222-182413-1eff.
- 2026-12-22T18:31Z Job 20261222-182413-1eff stopped after a clean clippy: an empty grep ended the script under the machine's pipefail (my script's fault, not the code's). Resubmitted as 20261222-183113-577e.
- 2026-12-22T18:45Z Job 20261222-183113-577e: clippy clean, 4 unit tests pass, the materials step 86 passes and 3 fails, the patched renderer and the backend's material.rs build.
  - Fail 1, both painters: the popup check sampled outside the popup (the probe centres a popup on its anchor). Fixed in the check.
  - Fail 2, pixman at scale 2: the corner band shows the bare blur. With the material off, the window's own corner is blocks of 2 pixels there: the painter's corner pieces are resampled, the cause T563 names. Now recorded, not judged, at any scale but 1 on pixman.
  - The step's measured time: 14.3 s pixman, 14.8 s gles (STEP_SECONDS 21, 22).
  - The frozen drag at pixman scale 2 blurred on all 24 frames (0 at scale 1; the auto drag after it at scale 2 froze with 0 blurs). The move rule's choice is not applied there. A temporary log now names why.
  - The components' build failed: translucent:bg-material was unknown to Tailwind. translucent: is now declared in utilities.css beside inactive:.
  - Resubmitted as 20261222-184533-1051.
- 2026-12-22T19:02Z Job 20261222-184533-1051 (279749b3) passed.
  - Compositor: clippy clean, 4 unit tests pass, the materials step has 89 passes and 0 fails (11.5 s pixman, 11.9 s gles). pixman's corner band is recorded at scales 2 and 1.5 (T563).
  - The renderer with the accessor patch builds, and so does the backend's material.rs. Behaviour parts windows, shell, shell-feed, menubar, shape, painter, window-size, closing, lifetime and patches: 189 passes, 0 fails. The style conformance matches.
  - The frozen drag at scale 2, named: the move rule's choice was carried over from the forced-live drag before it.
  - A choice was reset only in a frame drawn with no grab. At scale 2 the release and the next press fell within one frame (frames of 17 ms), so the second move kept the first move's 'live'.
  - Fix (8ec?): the compositor counts the grabs as they start, and a choice belongs to its grab.
  - The accessor patch applies at the pin with P1 (popup-parent-state) and P0 (popup-cpu-frames) after it; checked by git apply in that order.
  - Job 20261222-190239-a75b: the three patches built in the pin's order, the match with the framework's material, the drag counts again, and the window and shell parts.
- 2026-12-22T19:02Z Correction to the last entry: the fix for the carried-over choice is commit aed071aa on kit/t530-blur-behind.
- 2026-12-22T19:03Z A fault found by the frozen-drag question and fixed: the choice between a live and a frozen blur for a move was kept from the previous move when a release and the next press fell within one frame, so a second drag could stay live where it should freeze. A choice now belongs to its grab. The materials step passes (89 lines, 11.5 s on the cpu painter and 11.9 s on the gpu one); ten behaviour parts pass on the renderer with the accessor patch (189 lines). The accessor patch is written and applies before the two popup patches.
- 2026-12-22T19:14Z Job 20261222-190239-a75b failed to compile: a stray brace was left when I took the temporary log out (my edit). Fixed. Also added, at the coordinator's word: a headless case of two moves within one frame, through a test request that releases and presses in one go. Resubmitted as 20261222-191426-5f91.
- 2026-12-22T19:25Z Job 20261222-191426-5f91 (12caecd2) passed.
  - The three renderer patches apply and build in the pin's order: wayland-surface, popup-parent-state, popup-cpu-frames. The window and shell parts all pass on it.
  - The frozen drag at pixman scale 2 now blurs 0 times in 24 frames (forced live: 24; the rule's own choice: 0).
  - The match with the framework's material, over the window inset by 30 pt, mean (worst) channel difference: llvmpipe light 1.4 (4), dark 2.1 (6); pixman light 1.6 (4), dark 2.2 (6). The blocks outside the window: 0. Proposed bound: mean 3, worst 8.
  - The new move case failed: the second press came within the double press's 500 ms and zoomed the window. The case now holds the first grab 0.6 s. Job 20261222-192518-f0e6 checks it.
- 2026-12-22T19:26Z The compositor's material against the framework's own, the same scene, 160,000 pixels: mean difference a channel 1.4 to 2.2 of 255, worst 4 to 6, on both painters, light and dark; the coordinator looked at two of the pairs and they read as one. Bound accepted: mean at most 3, worst at most 8.
  - The frozen drag at scale 2 on the cpu painter now blurs 0 times in 24 frames (7.5 ms a frame against 17.4 live).
  - The renderer patch for the window's surface is final and applies before the two popup patches, proved in one build.
  - Both outside readers started on the compositor half: what a client can make the compositor spend, hold and learn.
- 2026-12-22T19:28Z Written while the line waits: the compositor's README now has the material (what it does, a security note, the materials step; a release and press within 0.5 s is a zoom by design), and the framework's behaviour check material.py, part material in shard 2: the frame's rectangle told, translucent: following the compositor on and off, after a resize, and nothing asked elsewhere. Next job: that part with shape and windows on the patched renderer.
- 2026-12-22T19:33Z Job 20261222-192518-f0e6 (23091b24) passed: clippy clean, 4 unit tests, the materials step 90 passes and 0 fails (pixman 12.5 s, gles 11.7 s), the move case among them. The framework's check is job 20261222-193348-2cb1.
- 2026-12-22T19:35Z Both outside readers answered on the compositor half, read whole by the coordinator. One declined the attack reading (recorded, not worked around) and gave a correctness one; the other gave the security reading.
  - What holds: the limits on what a client sends (16 rectangles, radius, coordinates), the protocol's states, and that no pixel returns to a client.
  - What does not: the frame's budget and the no-idle-frames claim. A static arrangement of about 20 surfaces keeps the compositor drawing for ever; 32 tiny surfaces behind a window deny its blur for good; on the cpu painter a client that shifts its rectangle a pixel a frame starves every other client; the area budget can reach three outputs; many identical rectangles multiply the cpu cost; binding the manager many times costs quadratic time.
  - Drawing faults both found: a part near a window's corner bleeds outside the rounded outline; overlapping rounded parts depend on their order; opaque regions can disagree with what is drawn.
  - Ruled: it does not land as it is. Each finding gets a fix and a check that fails without it; the scheduling becomes one pure function with a test of its invariants and the readers' arrangements as named cases; clients are served in turn; then one second look by the reader that gave the security reading. A trial image from the branch may show the blur to the owner meanwhile.
- 2026-12-22T19:38Z The renderer pin that the app half needs is made (pin-2026-12-22m: the surface accessor and the three popup patches, each read whole by the coordinator) and is in its own full run on kit/pin-m, 51151275230.
- 2026-12-22T19:40Z Both outside readers' answers read whole (via the coordinator, #2895): the compositor half does not land as it is.
  - Reader two: bounds 2 and 3 fail (S1 to S6), and the per-client timing channel (S7).
  - Reader one: the outline clip (F2), overlapping parts and reused cpu pictures (F1, F3), the state event's wording, the radius range, stats.kept.
  - The coordinator's ruling: the scheduling becomes one pure function (plan all, then decide, then draw), with unit cases for each arrangement and a randomized test of the stated invariants; owed served oldest first across clients in turn; one job, then one second look by reader two.
- 2026-12-22T19:40Z Plan of the fixes, as read in blur.rs:
  - schedule::decide(items, idle, caps): a pure function. Each item has its client, area, bytes, wants, owed since, picture, and whether the picture is reusable or frozen. It returns a decision for each (keep, blur, defer, without), the evictions with whom they serve, and whether to ask another frame.
  - Any one region is at most one output, which is half the budget, so the escape for a blur larger than the budget goes, and S4 with it.
  - Planning is capped: at most 64 materials a frame, chosen in turn across clients. Blurs done are capped at 32.
  - pixman freezes only a window under the compositor's grab, never on a client's set_rects. A frozen material is never owed and asks for no frame. Releasing the grab asks for one frame.
  - Coverage is one rule in both painters, the parts' union times the outline's own coverage. The opaque region comes from the same rule. A cpu picture is reused only when its mask is unchanged.
  - The material.rs managers are kept by id; the XML wording is fixed.
- 2026-12-22T19:42Z Framework behaviour check, job 20261222-193348-2cb1 (app branch at 7c6198be8): shape and windows pass, material 9 PASS 4 FAIL.
  - Pass: told, translucent, off-opaque, resized, elsewhere.
  - Fail: drawn. The compositor ran no prepass with a material, so the rects told never reached its scene.
  - Fail: on-again. The app did not hear that state went back to 1.
  - Diagnosis job 20261222-194238-e645 runs the material part again with the app's Wayland requests logged.
- 2026-12-22T19:43Z The agent read both readings and gave its plan and estimate: about 4 to 5 hours of writing, then one remote job, then the coordinator's reading and one second outside look. The scheduling becomes one pure function (plan all, decide, then draw), clients served in turns, at most half a frame's budget to one client while another waits; stated bounds: an owed material served within 64 frames, a static scene asks no frame after at most 64. Accepted by the coordinator with four additions (the turn's start moves each frame; no seam between parts side by side; the one-frame lag of a material over another said plainly; each finding's failing case named).
- 2026-12-22T19:52Z The framework check's failures, diagnosed from both sides' protocol logs (jobs 20261222-194238-e645 and 20261222-194732-4fc4):
  - drawn: the test raced. The app told its rects and committed them, and the compositor applied them, but the check read the compositor before its next frame. It now waits up to 5 s for the compositor to plan the material.
  - on-again: a real fault. The app read the compositor's answer only after a frame, so an idle window never heard state 1. A thread of ours (kit-material) now reads the queue alongside the renderer's own reads and hands each change to the view at once.
  - Committed on the app branch at 6c6d7ba2a. Job 20261222-195223-ae57 runs the check again.
- 2026-12-22T19:59Z Remote machine: slot 2 broken since 19:49Z (coordinator, #2974); no new remote job until it is repaired.
  - My jobs ran 'git fetch' inside the slot, to read two patch files from the t535 branch. A fetch can start gc --auto, which prunes worktrees, so my fetch is a possible cause. I told the coordinator.
  - My scripts no longer run any git command against the slot's repository.
- 2026-12-22T20:00Z App branch: kit/pin-m merged in (ff29bd9bf), as the coordinator's rule allows ('merge it into your branch first'). The temporary [patch] block and the proposed/ copy of the accessor are gone; the lock and Cargo.toml equal pin-m's. Job 20261222-200027-55b2 runs the framework check on the pinned renderer.
- 2026-12-22T20:11Z Readers' round: the compositor's fixes are committed (76cb7dafe): the scheduler as one pure function (schedule.rs), the coverage rule with the outline kept apart, managers by id, the protocol's state as availability, and the new checks. Job 20261222-201141-37c2 builds them and runs the unit tests, the materials step and clippy.
  - App half, a finding: job 20261222-200027-55b2 passed, but the compositor's stats in it show the window's material never seen (seen 0, blurs 0). The renderer's window is opaque by default (an opaque region over the whole window, an opaque buffer format), so the compositor rightly hid the material behind it.
  - Fix (ba692ab5c): a bare window on our compositor opens transparent.
  - The check now asks for a blur seen (seen 1, blurs at least 1), so it would have failed before the fix.
- 2026-12-22T20:16Z Found by the agent: the framework's material check passed without proving anything, because the renderer opens windows opaque, so the compositor correctly hid the material behind the window's own surface. Its first fix made every window without a title bar transparent to the compositor, which is every app of ours.
  - Ruled by the coordinator: not that. The window still declares what is opaque, and our backend declares it: the whole window when it has no translucent material (nothing changes, with a check), the window less the material's rects when it has, set in the same commit as the material. A fork patch only if the renderer overrides it.
  - The compositor half's rework for the readers' findings is committed, each finding with its named failing case; not compiled yet.
- 2026-12-22T20:18Z Compositor job 20261222-201141-37c2: it compiled, and the 19 unit tests pass: the scheduler's cases, the randomized invariants and the coverage rule. The materials step: 99 passes and 3 failures, which take 34 s.
  - The managers case (both renderers): the probe never answered, because it bound thousands of managers without reading the compositor's answers. It now does a roundtrip every 256.
  - The popup case, OpenGL ES only: (158, 155, 123), not yet understood. The case now prints what it saw.
  - Clippy: two findings in the tests, fixed.
  - Job 20261222-201832-c7ea runs it all again.
  - Coordinator #3035: no transparency on every window. The window says what is opaque: the whole window without material, the window less its material's rects with material.
- 2026-12-22T20:25Z The opaque region (coordinator #3035). A finding: at pin m the renderer sets the window's opaque region itself, from its event loop. It does so at creation, at every configure and resize, and at a change of the corner radius. That overrides the backend's. Asked the coordinator whether to propose a fork patch (the host owns the region).
  - Written meanwhile (10b4a5ca1), on the app branch:
  - The backend says what is opaque after every drawn frame: all of the window but its corners in the opaque form, and less the material's rects when translucent and still.
  - None while the rects change, and none for a frame before the translucent form is painted.
  - Unit tests for the region.
  - The check reads the region from the compositor (a new 'opaque' field in its windows report).
  - New cases: a divided-layout window occluding a material window, and a resize with no stale pixels.
  - The compositor branch is merged into the app branch (8b0da11fa).
- 2026-12-22T20:25Z The renderer pin with this task's patches (pin-2026-12-22m) is on main as 9fe20931, from run 51151275230 read by the coordinator: every job green on both architectures, the same counts as main, no failure, and its 808 pictures identical to main's byte for byte. Nothing on main uses the new calls yet.
- 2026-12-22T20:26Z The renderer resets a window's opaque region from its own event loop, so the backend's declaration is overridden at every activation and resize. Approved by the coordinator: a small patch to our fork by which the host owns the opaque region of a window opened with alpha; it goes into the next pin. The one-frame lag when a material's area changes is to be decided on evidence: a cheap conservative rule first, and a check with a material that jumps 200 pt in one frame.
  - The compositor half compiled at its first try: 19 unit tests pass, the scheduler's cases and randomized invariants among them; the materials step 99 of 102, the three being fixed or traced.
- 2026-12-22T20:33Z Coordinator #3048: the fork patch is approved. Written as kit/patches/rune/proposed/host-opaque-region.patch (43 lines, 6 files in rune-window and rune-host), with its row in the patches README.
  - A window opened transparent can be told that the host owns its opaque region; the renderer then never sets or clears it. Unset, nothing changes.
  - App branch 5dfa2e864: the backend takes the region at open and tells it only when it changes.
  - It clears the region when a batch of the app's is applied or the size changes, before that frame is drawn.
  - A new check: a panel of material that jumps 200 pt, with sampled pictures of the strip (the compositor's picture request now takes a rect).
  - The app job builds against the patched renderer: a copy of cargo's checkout of the pin, and a [patch] block added for that job only. The committed lock is checked whole first.
  - Compositor job 20261222-201832-c7ea: 102 passes, 1 failure (the popup on OpenGL ES), clippy clean. Job 20261222-203031-ee7f runs OpenGL ES alone, with a grid of what it sees.
- 2026-12-22T20:39Z The popup case's colour on OpenGL ES (158, 155, 123): the grid of job 20261222-203031-ee7f shows the popup's material right everywhere (205, 228, 251) but at the sampled point and one point above it.
  - Those two points are under the pointer: the stacked case's drag ends at the output's middle (back window +180,+115), and on OpenGL ES no later case moves it; on pixman the move cases take it elsewhere.
  - The case now shows it on both painters (the pointer put at +178,+125, the pixel printed) and takes the pointer away before judging (b5a27d2ed). Job 20261222-203941-c91f runs it.
- 2026-12-22T20:51Z Popup cause confirmed by job 20261222-203941-c91f (b5a27d2ed): with the pointer put at +178,+125 both painters show (158, 155, 123) at +180,+130; with it taken away, the popup's material is right.
  - Materials step: 104 passed, 0 failed, 31 s; unit tests blur/material/schedule 19 passed; clippy exit 0.
  - App job 20261222-205108-95c1 (5dfa2e864, the renderer with the proposed host-opaque-region patch, applied at job time) started.
- 2026-12-22T20:55Z The compositor half is green on the remote machine at b5a27d2ed: 19 unit tests (the scheduler's cases and its randomized invariants), the materials step 104 of 104 on both painters, clippy clean. The last failure was the check's own pointer over the sampled pixel, proved on both painters.
  - The coordinator read the protocol, its handler, the scheduler and the planning and prepass whole. The handler is clean. Three points to the agent: a search inside a loop that makes the change test quadratic in the surfaces behind a material; a blur that fails is tried and logged again every frame without end; a client stopped at half the budget stays stopped after the others have finished (safe, not work-conserving).
  - The one second look by the outside reader that gave the security reading is started, on the whole reworked source with the eight earlier findings and six new questions.
- 2026-12-22T20:59Z The coordinator's three points of #3089, written in 5de497caa (not run yet):
  - changed: one walk of the elements behind with a cursor (changed_in, pure); unit case what_changed_behind_is_one_walk_of_the_elements: 50 committing surfaces look at 50 ids, 500 at 500.
  - A blur that fails: given up after 3 in a row until its size or the scale changes; the log line at most once a second with a count; headless 'failing' with set_material's fail (test input only).
  - decide's half cap: not a two-line change; left, said in schedule.rs's header.
  - The app job's first try failed at once: the container has no patch command; it uses git apply now (job 20261222-205618-4285 runs).
- 2026-12-22T21:02Z App job 20261222-205618-4285 failed to compile: the patch was not in the copy. git apply run inside the repository's build/ folder skipped every path, without a word; it now runs from the repository's top with --directory, and the job checks the function is in the copy.
  - The remote machine refused the next start: 14 GB free, a run needs 15. A loop retries every 2.5 minutes; I am waiting on the machine's disk.
- 2026-12-22T21:06Z The second outside look is in and read whole by the coordinator: it does not merge as it is.
  - Gone: the cpu painter's starvation, the area budget, the cost of many binds, overlapping rectangles' cost, the parts' order.
  - Not gone: past 64 materials a static scene keeps the compositor drawing for ever (a material not chosen in a frame loses its picture, which is damage for those in front), and an honest window's blur can be denied for good (its claim is wiped each time the rotation leaves it out); many connections defeat the turns between clients.
  - New: the change test is quadratic in the surfaces behind a material; a blur that fails is retried and logged every frame and can keep frames coming; what is kept of the elements behind is unbounded; the rounded outline is applied once for each overlapping part.
  - Unchanged and already told to the owner: a client can tell from its frame timing when something behind it changes; the reader adds roughly where, and how much of it windows in front cover. No pixel reaches a client.
  - The coordinator's ruling, since a second failed look questions the design: the scheduling gets smaller, not more fixes. No rotation (the shell's pieces, the focused window, then front to back, at most 64; the rest drawn without and costing nothing); no turns per client (oldest owed first); the whole per-frame transition a pure function, tested by simulating frames on random arrangements with the reader's as named cases. One limit is accepted and written down: an app with 64 material surfaces in front of a window denies that window its blur while they stay there, the shell and the focused window excepted.
- 2026-12-22T21:11Z Second look (reader two) on the readers' round: do not merge as it is. S3 to S6 and C2 gone; S1, S2 not (past 64 materials: the rotation), N1 to N6 new. The coordinator changed the design to a smaller one (#3103): no rotation (taking part a pure function of the scene: shell, focused, front to back, 64), no turns by client, the whole frame's transition pure (step), simulated frames in the tests; N3, N4, N6, C1 fixed in it; README limits for N2 and N5. The app half parked.
