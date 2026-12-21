---
id: T182
title: Window animations: the backdrop blur stays on while the window animates
status: done
owner: window animation agent
area: kit
created: 2026-12-18
updated: 2026-12-18T14:11Z
parent: T146
---

## Goal

The owner, 2026-12-18, after trying the window animations page on the Mac: "Window animation: the blur isn't active during the animation. That's a problem."

While a translucent window opens or closes (a turn in depth, a scale, an opacity change), its backdrop blur is not drawn: the window shows the wallpaper sharp through its chrome and the blur comes back when the animation rests.

The page does not switch the material off itself.

Wanted: the material stays blurred through the whole animation, on the GPU painter first (the owner's Mac), and on the software painter too.

## Done when

- [x] The cause found and written down: which of the animation's properties drops the blur (a turn in depth, a scale, an opacity below one, the presence transition, the perspective), on which painter, and where in the renderer or the backend it is decided;
  - shown in pictures of a held intermediate frame on the GPU painter (the macOS test VM)
- [x] Fixed: the backdrop blur is drawn at every frame of every animation on the page, with the blurred backdrop following the window's transformed shape;
  - a renderer change comes to the coordinator as a patch file against the fork's tip, with what it costs per frame measured
- [x] A check holds it: at a held point of the opening and of the closing, the chrome's pixels are the blurred wallpaper's and not the sharp one's, light and dark;
  - on the GPU painter in the macOS test VM, and on the software painter where it can draw the animation
- [ ] The workflow run read by the coordinator; landed on main; a held intermediate frame looked at from the Mac's GPU renderer by the coordinator before the owner is told

## Log

- 2026-12-18T09:12Z started
- 2026-12-18T09:26Z Cause, proven on the GPU painter (macOS VM, renderer at 950b7f0a): the renderer draws an element that has a 3D turn, a scale along one axis, or a descendant under an opacity below 1 as an isolated layer, off screen, before the frame's main pass;
  - a backdrop blur inside such a layer samples what that layer has drawn so far (empty), so the chrome shows its tint over the sharp wallpaper.
  - Intended renderer behavior, written in El::backdrop_blur's doc ('Inside an ancestor drawn as one layer ... the backdrop is what that layer has drawn so far, matching CSS's Backdrop Root');
  - layers are encoded in Renderer::encode_layers_timed_for_rects_impl (rune-render layers/encode.rs) before the root pass.
  - Probe (frosted panel over 4 pt stripes, contrast of the panel 4 pt apart; 0 = fully blurred, light/dark): rest 0.000/0.000; ancestor opacity 0.7 0.431/0.518 (sharp);
  - own opacity 0.7 0.129/0.153 (blur kept, faded with it); uniform scale 0.9 0.000 (kept: no layer);
  - scaleY 0.9 0.188/0.310 (lost); rotateX 10 with perspective, on an ancestor or on the panel itself, 0.188/0.310 (lost);
  - perspective alone 0.000; offset 0.000. The page's held opening at 0.5 (top first) shows the sidebar's tiles sharp through the chrome, blurred again at rest.
  - The page sets no presence transition (presence is opt-in in the backend), so that wrapper is not involved.
- 2026-12-18T09:47Z GPU renderer patch (see-through backdrop blur) written against the fork tip 950b7f0a; type-checks on Linux; built into the native module in the macOS VM.
  - Probe on the GPU painter after (contrast light/dark, 0 = blurred): ancestor scaleY 0.9 0.188/0.310 -> 0/0; ancestor and own rotateX 0.188/0.310 -> 0/0;
  - ancestor opacity 0.7 0.431/0.518 -> 0.298/0.302 (the blurred panel at 70% over the sharp stripes, as CSS draws it);
  - rest, uniform scale, offset, perspective unchanged at 0. Held frames of the page (top opening at 0.5 dark, fade opening at 0.5 light, closing at 0.5) show the chrome blurred while it turns and fades.
  - Next: the software painter, cost, the check.
- 2026-12-18T10:00Z Software painter fix (same patch, cpu_boot): a layer drawn apart only because it fades and holds a backdrop blur now paints the window behind it into its target, and its blurs read the layer's pixels over that.
  - Probe on Linux's software painter: ancestor opacity 0.7 0.431/0.518 -> 0.302/0.302, equal to the GPU's.
  - ScaleY and rotateX stay unblurred there: that painter does not draw those turns at all and draws the layer flat without its blurs (T156), so they are a GAP on it, never on the GPU.
- 2026-12-18T10:38Z Check written (apps/prototypes/test/window-motion.mjs, blurred-*): held top opening 0.3, top closing 0.15, fade opening 0.5, fade closing 0.1, light and dark;
  - how much of the sharp wallpaper's detail shows through the sidebar (regression of the over-picture minus over-plain frame's fine detail on the wallpaper's), at most 1 - opacity + 0.03.
  - GPU painter, macOS VM, live canvas (new --live option): before the patch all 8 fail (fade opening 16%/14% against 9%, top opening 11%/8% against 3%, closings 29-36% against 26-31%);
  - after, all 8 pass (fade opening 7%, top opening 1%/0%, top closing 29%, fade closing 23%, i.e. 1 - opacity).
  - Software painter, Linux headless: fade 4 fail before, pass after (7% and 23%); top is a GAP there (T156).
  - Until the pin carries the patch the 8 are listed as GAP naming the patch, so the run stays green and the pin move must drop them.
  - The VM's live canvas also fails held-0.5, held-1 and tilt-drawn before and after alike: silhouette() compares to the PLAIN constant, which a screen's colour profile shifts (not this task's).
- 2026-12-18T10:59Z Pushed eed0532b to kit/t182 (run 50281156547):
  - the check (8 blurred-* checks, listed as gaps until the pin carries the patch; --live option), the proposal doc's note,
  - and the renderer patch as kit/patches/rune/proposed/see-through-backdrop-blur.patch against the fork's 950b7f0a (applies cleanly; type-checked on Linux; built into the native module on macOS and Linux).
  - Software painter cost after limiting its repaint behind the window to the tiles the blurs sample: within noise (fade scale 1: 44.3/47.1/49.1 ms before, 46.7/47.8 after; scale 2: 212/185/194 before, 178/184 after);
  - painting the whole window behind cost 9 ms at scale 1 and 80 ms at scale 2. GPU (VM): encode +0.1-0.3 ms, interval 16.5 ms kept.
- 2026-12-18T10:59Z checked: The cause found and written down: which of the animation's properties drops the blur (a turn in depth, a scale, an opacity below one, the presence transition, the perspective), on which painter, and where in the renderer or the backend it is decided;
  - shown in pictures of a held intermediate frame on the GPU painter (the macOS test VM)
- 2026-12-18T10:59Z checked: Fixed: the backdrop blur is drawn at every frame of every animation on the page, with the blurred backdrop following the window's transformed shape;
  - a renderer change comes to the coordinator as a patch file against the fork's tip, with what it costs per frame measured
- 2026-12-18T10:59Z checked: A check holds it: at a held point of the opening and of the closing, the chrome's pixels are the blurred wallpaper's and not the sharp one's, light and dark;
  - on the GPU painter in the macOS test VM, and on the software painter where it can draw the animation
- 2026-12-18T11:15Z Run 50281156547 on eed0532b passed (arm64: build 4m00, conformance 9m33, behaviour shards 10m18 and 9m46).
  - In its windows part the 8 blurred-* checks print as GAP: the top kind's for T156, the fade's because the pin does not carry the patch yet.
  - Done on my side; the patch file and the gap entries are for the coordinator (fork commit, pin move, remove the T182 gap entries with it).
- 2026-12-18T11:49Z The renderer patch is not committed to the fork: sent back.
  - The coordinator read all of it and had a second review made by a different model on the renderer's source (read only, in a scratch folder, nothing of the project named).
  - Both found: when the frame's pass cannot be split at a deferred layer, its whole subtree is not drawn that frame;
  - blur-atlas passes still run in the first loop and can sample deferred children before they are drawn.
  - The second review adds, each to be confirmed or refuted by the agent with a test: on the software painter, the background reconstruction calls the full raster again, which reconstructs earlier see-through layers in turn (work that doubles with each overlapping fading blurred layer);
  - the parent's damage does not know which window pixels such a blur reads (stale tiles);
  - the armed flag can stay set across frames and defer a layer under a caller's pass, and one documented call sequence encodes the subtree twice;
  - the blur's region is clipped to the viewport before the transform; one blur behind the eye plane removes its layer's other blurs;
  - overlapping sample regions underlay the window twice; the color conversion looks at the renderer's main format, not the copy's;
  - the reconstruction drops the clear color and the halo outside the layer's tight target; layers isolated for a drop shadow are eligible;
  - the window copy is not released with the other backdrops when a window is hidden or idle; inline shaders on a Metal build without the runtime shader compiler.
  - Found sound: the partial-damage hand-over, the transform's direction, the copy's reuse between roots, scissors, threading, and no allocation on frames without such a blur.
- 2026-12-18T11:51Z Coordinator review back: the patch does not go on the fork as is; a second static review (15 findings) to confirm or refute one by one.
  - Reworking: merge origin/main, rebase the patch on the fork's new tip 30d8d9a9, then the findings in the coordinator's order.
- 2026-12-18T12:03Z Rework, software painter, review #2 confirmed by a test: a probe of N overlapping windows at opacity 0.9, each with a blurred sidebar, drawn by the headless canvas at scale 2 on the build machine.
  - Unpatched: 38 to 48 ms a shot for N = 1 to 12. Patched: 39 to 48 ms up to N = 10; at N = 11 and 12 the canvas stops answering (no answer in 8 s; the process stays up, no panic in its log; three runs).
  - Each see-through layer rebuilds what is behind it through the full raster, which rebuilds the earlier ones again, so the work grows with depth until it runs away.
  - The renderer's damage (#3) and the clear color and halo (#11, #12) come on top.
  - Making it sound means drawing those layers inside the main pass in order, as the GPU path does, which is a restructuring of the software painter's prerender.
  - I am proposing to the coordinator to ship the GPU part alone and leave the software painter unchanged.
- 2026-12-18T12:11Z Rework, review findings, verdicts (GPU). #1 confirmed by reading: split_raw fails when no backdrop of the format is pooled, when the pass is not the renderer's own, or when the target has no usable copy path, and the deferred subtree was then never drawn.
  - Fixed: the decision moved to the entry point that owns the pass (begin_see_through), which runs the split's own planning (try_plan_split, factored out as can_split_from) on that target for every root and defers nothing unless all succeed;
  - a pass the renderer owns is only ever parked inside a split, so the split cannot then fail. #6 confirmed by reading, both cases. Fixed: no armed flag;
  - the decision lives in a guard for one entry point's call (cleared when it returns), and the composite tests it, so encode_layers followed by draw_range or draw_target_range_with draws everything before the pass as before.
  - The decision is not passed as a parameter because the encode goes through the layer hooks' registered function pointers;
  - the guard gives the same scoping. #4 confirmed by reading (the atlas passes ran at their depth in the first loop and not in the deferred one).
  - Fixed: a root whose subtree holds anything other than plain rendered, inline or skipped layers (the blur atlas, tiles, caches) is not deferred.
- 2026-12-18T12:11Z Rework, verdicts (GPU, continued). #7 confirmed, and it is older than this change: the ordinary blur preparation also drops a blur whose untransformed rectangle lies outside the window, in any transformed layer, so planning the read through the transform alone would not draw it.
  - Not fixed here; for the window animations the untransformed window lies inside the window. #8 confirmed: one corner behind the eye removed the whole layer.
  - Fixed: per blur, and such a blur reads the whole window instead. #9: the overlapping regions part confirmed and fixed (one underlay draw over the union of the regions).
  - The translucent part confirmed only for a translucent window behind: over an opaque window the blurred backdrop is opaque and nothing counts twice.
  - Documented, not changed. #10 confirmed: the conversion was decided from the renderer's main format.
  - Fixed: the copy decodes when its source format holds sRGB-encoded values, and the underlay encodes when its backdrop does, both chosen from the actual formats at the draw. #12 (GPU) confirmed: paint in a layer on the way, before the next layer down, was missing under the blur.
  - Fixed: such a chain is not deferred. #13 confirmed by reading decide.rs (a drop shadow or isolation alone isolates a layer).
  - Fixed: both excluded, and the blur's clips are applied (a clipped-out blur plans nothing; the read is the shown part out to its reach).
- 2026-12-18T12:11Z Rework, verdicts (GPU, resources). #14 confirmed: the copy was released only when a later frame planned none, and was not counted.
  - Fixed: released with the other backdrop copies at idle rest, hidden rest, trim and park (and the pipelines too when hidden or parked), and counted with them in BlurSurfaces and the pool report.
  - The copy was Rgba16Float only to hold either encoding; it is Rgba8UnormSrgb now (half the memory: 4 bytes a pixel of the region read). #15 confirmed: no checks.
  - Fixed: a copy larger than max_texture_dimension_2d, or uniforms beyond max_buffer_size, leave the frame drawn the old way. #5 confirmed for that configuration: every other built-in shader of the fork is listed in the precompiled Metal inventory, and these two are not.
  - Our macOS build uses the renderer's default features, which include the runtime WGSL compiler (metal-wgsl-compiler), so it is not affected.
  - Registering them means running the fork's precompile script, which runs the fork's own test suite (not allowed here).
  - Instead the feature is off at compile time on native Metal without the compiler, and the layers draw as before.
- 2026-12-18T12:12Z Rework: waiting on two builds of the native module in the macOS VM (before at 30d8d9a9, after with the reworked patch), each 15 to 25 minutes at three jobs;
  - the VM's kit copy was moved to the branch's merge with main. Meanwhile the kit side: the fade checks become gaps on the software painter, and the docs say the change is the GPU painter's.
- 2026-12-18T12:20Z Rework, check in the macOS VM (GPU, live canvas, kit at the branch's merge with main, renderer at 30d8d9a9 before and with the reworked patch after):
  - the eight blurred checks fail before and pass after, with the same numbers as the first round (share of the sharp wallpaper's detail through the sidebar, light/dark):
  - top opening 11/8% before, 1/0% after (limit 3%);
  - top closing 36/34% before, 29/29% after (31%); fade opening 16/14% before, 7/7% after (9%);
  - fade closing 31/29% before, 23/23% after (26%).
  - The rest of the part gives the same results before and after (held-0.5, held-1, tilt-drawn and T183's opacity-untouched fail both ways on the VM's live canvas, as before).
- 2026-12-18T12:27Z Rework, measurements (macOS VM, GPU).
  - Frame cost on the window page, alternating runs, two rounds, encode median: material top 0.88/1.08 ms before, 1.18/0.99 after (first round: 0.97/1.10 before, 1.28/1.13 after);
  - material fade 1.30/1.36 before, 1.47/1.09 after (first round: 1.42/1.48, 1.57/1.55); interval 16.3 to 16.7 ms throughout.
  - N stacked fading windows with blurred sidebars, encode median N=1/2/4/8/12: before 0.52-0.62, 0.53-0.60, 0.77-0.80, 0.90-1.25, 1.24-1.41 ms;
  - after 0.50-0.52, 0.55-0.57, 0.75-0.92, 1.14-1.62, 1.46-1.68 ms, the top sidebar blurred. Probes: a faded child in an El::blur subtree inside a fading layer is drawn before and after;
  - a frosted panel under paint in a layer on the way draws as before the change (my probe's pass threshold was wrong: the 51 of detail is the 20% that the container's 0.8 opacity lets through, identical before and after).
  - Not checkable from kit: a target without a copy usage (#1) and a caller's own pass (#6): those rest on the code, the split's own planning and a guard scoped to one call.
  - Patch regenerated against 30d8d9a9 (checked that it applies), pushed in fe890968.
- 2026-12-18T12:45Z Rework done on kit/t182 (fe890968): run 50295207456 passed (arm64: build, conformance, unit-pictures, both behaviour shards).
  - The renderer is unpatched at the pin, so its blurred-* checks are gaps there, the fade's now for the software painter's own reason as well. Waiting on the coordinator's review; nothing marked done.
- 2026-12-18T12:48Z Second round read by the coordinator against the fork's source:
  - GPU only now (the software painter's part is out: with 11 overlapping fading blurred windows the patched painter stopped answering), the decision taken per call from the split's own planning, atlas and cache subtrees not deferred, the copy in 8-bit sRGB, released and counted with the backdrops.
  - Not yet committed to the fork:
  - four small changes asked (the 'draws before' test must not refuse for inline ancestors above the outermost rendered layer, which would lose the blur on a desktop that groups its windows; the copy and the underlay check the backdrop they are handed against the origins the uniforms were written for; the per-call flag restores its previous value; a failed split turns the feature off until the next release instead of leaving a layer undrawn).
  - Known costs to state: whole-frame redraw while such a blur is on screen; no blur while animating in the software painter's pictures.
- 2026-12-18T13:01Z Coordinator's four points, done in fcb80282 ([skip ci]; patch regenerated against 30d8d9a9, checked to apply).
  - 1: what is drawn before the next layer down refuses only inside a rendered layer; an inline ancestor above the outermost one is read.
  - 2: the copy and the underlay act only on the backdrops (format and origin) the uniforms were prepared for, and begin_see_through defers only when the frame's format is the prepared one;
  - otherwise the blur reads its layer alone and the layers are drawn. 3: the guard restores the previous value.
  - 4: a failed split sets a flag that stops deferral until the next release, logged once. Known limits added to the message (whole frames while such a blur is on screen; HDR clamped).
  - VM, new module: the eight blurred checks pass with the same numbers; at N=12 stacked windows, encode 1.43 to 1.78 ms against 1.60 to 1.79 before.
  - Point 1's probe: two windows in a clipped screen frame that draws the wallpaper first, one held faded or scaled: blurred after (scale: 0.0 of detail against 8.8 before).
  - But the first rework gives the same result there: in kit's canvas neither a rounded nor a square clipped frame becomes a layer in the plan, so I could not build the inline-ancestor case from a page;
  - the fix rests on reading.
- 2026-12-18T13:02Z Third round read by the coordinator (the delta: the inline rule, the backdrops the uniforms were written for checked at the copy and the underlay, the per-call flag restored, a failed split turns the feature off until the next release) and committed to the fork:
  - patched is 752c5e70, one commit on 30d8d9a9.
  - Not tagged yet: the tag follows kit's pin. The agent now moves the pin on kit/t182 and makes the run that puts kit's full suites on the patched renderer for the first time.
- 2026-12-18T13:04Z Pin move on kit/t182 (05738a79, after merging origin/main): kit/Cargo.toml and the lock to the fork's 752c5e70 (the lock changes only the revision lines);
  - the patch's note moved from proposed/ into kit/patches/rune/README.md; the GPU blurred-* gaps deleted, the software painter's kept.
  - Run 50300937138 with the x86_64 and macOS jobs.
- 2026-12-18T13:30Z Run 50300937138 on 05738a79 (pin 752c5e70) passed, all 15 jobs, x86_64 and macOS included.
  - Read: pictures, all 586 shots on arm64 and on x86_64 are byte-identical to main's run 50300663009 on the merged commit (the job itself compares nothing: its '0 failed' means drawn).
  - Unit-pictures 672 PASS each arch; conformance 212 PASS and 1 KNOWN (scroll.replay.regrab-bounce, T098, the same on main);
  - behaviour-1 521 PASS, behaviour-2 350 PASS and the 10 window-motion gaps of the software painter (T156 turn, T182 fade), each arch; no FAIL, no UNJUDGED;
  - the macOS job compiled the native module, with kit-backend-rune's two warnings, which main has too.
- 2026-12-18T13:34Z Landed on main as d80f423c (run 50300937138 read by the coordinator: 15 jobs green, x86_64 and the macOS compile included; the agent compared all 586 pictures byte for byte with main's on both architectures: identical).
  - The fork is tagged pin-2026-12-18d at 752c5e70.
  - The Mac module rebuilt on the new pin (126 s with the workspace install), the owner's canvas, Tasks app and reference window reopened: canvas healthy, 162 entries.
  - Not yet seen by the coordinator: held frames on the macOS GPU (no way to hold a frame off-screen on the owner's Mac; pictures asked from the VM).
- 2026-12-18T13:41Z Held shots for the coordinator, in the main checkout's gitignored build/t182/held/:
  - the window page held part way on the live canvas in the macOS VM (GPU), picture wallpaper, material chrome, top opening at 0.3 and fade opening at 0.5, light and dark, from the unpatched module (30d8d9a9) and the patched one (752c5e70's patch), named <kind>-open-<hold>-<appearance>-before|after.png.
  - They are at scale 1, not 2: a canvas on a screen shoots at the screen's scale, which is 1 in the VM, and the headless canvas, which allows other scales, needs sway and does not run on macOS.
  - Left behind, all to be removed when no longer wanted. macOS VM: ~/rouge-test/t182, 6.5 GB in all: src (the kit checkout and its build, 5.9 GB), rune (the renderer clone, 518 MB), three native modules (33 MB each), the shots and logs (about 12 MB);
  - no canvas left running.
  - Linux build machine: ~/t182-target (2.8 GB, the type-check's target folder), ~/t182-rune (339 MB, a one-commit copy of the renderer), ~/t182-addon-before.node and ~/t182-addon-after.node (38 and 39 MB), ~/t182-wm-*, ~/t182-repro, ~/t182-cpu and logs (about 8 MB), /tmp/t182-stack.png (8 KB);
  - also ~/t146 (5.4 GB), the kit copy this task built in, made for T146.
  - Mac, inside the project: the worktree's gitignored build/t182 (818 MB, of which the renderer's scratch clone is 406 MB) and the main checkout's build/t182 (about 2 MB with the shots).
- 2026-12-18T13:41Z Held frames from the macOS test VM's GPU read by the coordinator (our canvas's own shots, scale 1, before and after the patch; kept in the gitignored build/t182/held): top opening at 0.3 in light and fade opening at 0.5 in dark.
  - Before, the wallpaper's squares show sharp through the sidebar and the toolbar; after, they are blurred, as at rest. Leftovers to clear at the next housekeeping: in the VM, the task's folder (6.5 GB);
  - in the kit build machine, the task's target folder (2.8 GB), renderer copy (339 MB) and modules; that machine has 469 GB free, so nothing is urgent.
- 2026-12-18T14:11Z done

## Result

Landed as d80f423c, the fork tagged pin-2026-12-18d at 752c5e70: on the GPU a window's material stays blurred while it opens and closes.

Main's run 50305523008 on that commit read by the coordinator: all 12 jobs green, both architectures and the macOS compile.

Held frames looked at by the coordinator from the macOS test VM's GPU, before and after (not from the owner's Mac, where a frame cannot be held off-screen): the wallpaper is sharp through the chrome before and blurred after.

Limits kept on record:
- the software painter is unchanged (its fade and turn checks stay listed as gaps);
- the frame is drawn whole while such a blur animates;
- exact over an opaque window.

The feel on the owner's screen is the owner's to judge.
