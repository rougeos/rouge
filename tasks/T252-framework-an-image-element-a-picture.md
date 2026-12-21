---
id: T252
title: Framework: an image element (a picture from a file or bytes), needed for the wallpaper, app icons and every app
status: done
owner: kit coordinator
area: kit
created: 2026-12-19
updated: 2026-12-19T14:09Z
---

## Goal

The framework has no image element (kit/packages/react/src/elements.ts says so): a kit app cannot draw a picture from a file or from bytes.

Found when the desktop's background, the first shell piece, had to draw a gradient in place of a wallpaper (T242).

The desktop needs it before its next pieces: a wallpaper from a file, app icons in the dock and the launcher, thumbnails; and every app will need it.

This task is the element end to end:
- the interface a developer writes (an Image in React and its Rust form: a source that is a path or bytes, how it fits its box (cover, contain, fill, none), a size it has before it loads so layout does not jump, what it shows while loading and when it fails, rounded corners with the rest of the style system, an accessible label),
- the wire format and the core, and the backend drawing it;
- decoding off the frame's path;
- which formats (PNG, JPEG, WebP and SVG at least; say what the renderer gives and what is missing);
- memory for large pictures (a wallpaper at the display's size, not the file's).

Nothing specific to the renderer in the interface.

## Done when

- [x] A short proposal of the interface read by the coordinator before it is built (props, fitting, loading and failure, formats, memory rule).
- [x] Built in the core, the backend, React and the component rules; canvas entries (fit modes, formats, a failed source, a large picture); unit tests, and behaviour checks in the workflow.
- [x] The desktop's background draws a wallpaper from a file with it, scaled to cover, on our image in a VM; memory and time to first frame against the gradient stated.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-19T09:19Z started
- 2026-12-19T09:21Z Started on branch kit/t252 from origin/main (f82ab3ae).
  - Read the renderer's image crate in the fork clone (read only): file_resized decodes straight to a box (contain, cover, stretch) on at most 4 shared decoder threads;
  - the cache shares by content for bytes and by path and size for files; PNG, JPEG, WebP, SVG (and GIF, BMP, ICO) are all already linked in our build, so no new licence;
  - the canvas's 'image' stage background is gradients and blurred shapes, not a picture; nothing in kit draws pixels yet.
  - Writing the proposal kit/docs/proposals/image.md.
- 2026-12-19T09:22Z Proposal pushed on kit/t252 as kit/docs/proposals/image.md (one commit, [skip ci]).
  - Licences read from the crates' own manifests in the OrbStack machine rouge-de-ts's cargo registry: zune-jpeg MIT/Apache-2.0/Zlib, image-webp and png MIT/Apache-2.0, moxcms BSD-3-Clause or Apache-2.0, tiny-skia BSD-3-Clause only (already in the build through the renderer).
  - Stopped for the coordinator's reading.
- 2026-12-19T09:23Z The proposal (kit/docs/proposals/image.md on kit/t252, 11ab724e) read and accepted by the coordinator.
  - Found: the renderer underneath already decodes PNG, JPEG, WebP and SVG off the frame's path and to a box, so no library and no licence is added. Rulings: fit defaults to contain;
  - a missing size is a development warning and an empty box; label or isDecorative is required by the types;
  - alignment through a small patch on the fork now; animations show their first frame;
  - URLs and more formats not built; holding a surface for its pictures belongs to the hand-over task, not here.
  - A picture is held at its drawn size (a 5K file on a 2560x1440 display: 14.7 MB held, against 59 to 79 MB at the file's size).
  - One licence note for the owner, not blocking: a crate the renderer already links is BSD-3-Clause, outside the MIT-or-Apache set though not copyleft.
- 2026-12-19T09:23Z checked: A short proposal of the interface read by the coordinator before it is built (props, fitting, loading and failure, formats, memory rule).
- 2026-12-19T09:24Z Proposal accepted with rulings.
  - Alignment needs no fork patch after all:
  - the renderer's El::surface_anchor(h, v) sets the anchor its shared fitting helper already uses for contain and cover, in both painters (read in the clone, crates/rune/src/el/visuals/image.rs and rune-image place.rs fit_in_exact). fit none:
  - a child at the picture's own size in points, placed by align, clipped.
  - So no patch is pushed; the pin stays at ec0203aa. Building: core and wire first.
- 2026-12-19T09:29Z Pushed cb4d143f [skip ci]: the core (kit_core::image: source, fit, align, states, the held-size rule, the bytes store, warnings), the kind image and its events load and loadfailed, the native module's putBytes and dropBytes,
  - the backend (image.rs: one picture cache per drawing thread, decoded at the laid-out box with no mips and no copy kept, a resize decoded again after 200 ms still, fit none as a child at its own size), the inspect state and fit, and the React Image (label or isDecorative, a union).
  - Compiling and testing on the remote machine, run 20261219-092856-3868, read by 09:50 UTC.
- 2026-12-19T09:33Z Pushed 1a962dad [skip ci]: canvas entries in a new group Images (fits, alignments, formats, failures, an 8K picture, corners and a shadow, icons at 16 points from 16 and 32 px files and SVG),
  - the test pictures under kit/tests/data/pictures made by kit/tests/tools/make-pictures.py (run once in the OrbStack machine rouge-de-ts through the shared lock; it uses Pillow, MIT-CMU licensed, already on that machine: a tool for making the files, not a dependency of the product or CI; the 8K PNG is 105 KB),
  - and the behaviour part images in the second shard.
  - Remote run 20261219-093310-8abf (type-check, native module, the images part), read by 09:55 UTC.
- 2026-12-19T09:35Z Pushed 9fd7f70b: kit/docs/images.md (the proposal now a pointer), the protocol's image kind, prop, bytes and events, the docs index.
  - Earlier remote run 20261219-093310-8abf on 1a962dad:
  - type-check and native module clean, the images part 7 of 7 (cover crops, contain letterboxes, cover aligned left, a missing file fails with its reason, bytes draw as the file, cover and the same source share one picture, inspect gives state and fit).
  - A Markdown push starts no run, so a run was asked for with ci macos (Rust changed); reading it every 3 minutes until 10:35 UTC.
- 2026-12-19T09:38Z Canvas snapshots of the Images group (remote, scale 2) read: fits, alignments, formats, corners and shadow, icons right.
  - Found and fixed in 03e1fdc5: (1) bytes made anew at each render handed over a new id each time, and the backend reported the dropped id as a failure;
  - missing bytes now mean a source already replaced (stays loading), and the doc says bytes are held by the array's identity;
  - (2) the 8K picture was still loading when the snapshot was taken, because inspect's idle did not count decodes; idle now waits (bounded) for no image loading;
  - (3) alignments stage too short. Remote run 20261219-093808-43e7 checks them, read by 10:05 UTC; workflow run 50471480143 on 9fd7f70b still running.
- 2026-12-19T09:39Z Remote run 20261219-093808-43e7 on 03e1fdc5: images part 7 of 7; snapshots now show the 8K picture drawn at 640 by 360 (it waited for the decode) and the bytes failing with the decoder's own reason.
  - One type error (a stage size not in the list) fixed in 07e0dba4 (the alignments entry sized to its content).
  - Pushed unmarked; workflow run 50471821279 (it replaced 50471480143), read every 3 minutes until 10:25 UTC.
- 2026-12-19T10:00Z Workflow run 50471821279 on 07e0dba4 passed: build, unit and pictures, conformance, both behaviour shards (images in the second), the shard check, and macOS compile (arm64; x86_64 not run on this branch).
  - The element is on kit/t252 with its canvas entries; reporting to the coordinator before the background part. Snapshots read: build/t252/canvas2 (outside the repo's tracked files).
- 2026-12-19T10:02Z The element landed on main as f57621ff after the coordinator read it:
  - six canvas pictures (fits, alignments, the four formats, the three failures, icons at two sizes, corners and shadow), the React component, the backend's loading code, the change to inspect's idle (accepted),
  - the run 50471821279 (green; the core's six image tests seen in the unit job's log), and on the tree merged with main the type-check (0) and the structure and style tests (10 of 10).
  - No fork patch was needed for alignment.
  - Two follow-ups for the same branch before the background part: onError gives a stable kind beside the decoder's text; one pending wake a picture during a resize, not a thread a layout.
- 2026-12-19T10:02Z checked: Built in the core, the backend, React and the component rules; canvas entries (fit modes, formats, a failed source, a large picture); unit tests, and behaviour checks in the workflow.
- 2026-12-19T10:07Z Follow-ups started on kit/t252 after merging origin/main (only conflict: docs/images.md, main's landed version taken). Pushed 51ca5b48 [skip ci]: onError({kind, detail});
  - the renderer's error is a bare string and gives only is_not_found() as a fact,
  - so the other kinds are found from the source on a thread of their own (our open and stat; the renderer's public probe_raster_with_format under the decode's limits and under none; a signature table of the formats we decode), never from the text;
  - the decision is a pure function in kit-core with tests. One pending settle timer for all pictures, re-armed by settle while a box moves.
  - Remote run 20261219-100702-1206 (types, core tests, native module, images part with the kinds and a 30-size resize), read by 10:35 UTC.
- 2026-12-19T10:09Z Remote run 20261219-100702-1206 on 51ca5b48: kit-core image tests 8 of 8 (two new: kinds from what was found, signatures), type-check and native module clean, the images part 10 of 10: missing notFound, corrupt corrupt, bytes unsupported, a folder unreadable, a 9000x9000 header tooLarge;
  - a box widened through 30 sizes in 0.83 s decoded for once after it stopped, 5 timers started (bound 6; the old code started one thread a layout, 30 here).
  - Docs pushed unmarked for the workflow's verdict.
- 2026-12-19T10:11Z Part 2 started (follow-up run 50474538234 on 0ac72117 still building).
  - Finding: kit-react start hands the app none of its arguments in the worker model (the default, and the background's): a worker's process.argv is only [node, bundle] (checked on the remote, Node 26).
  - So launch.mjs now passes the command line's arguments to the worker (one line, in packages/cli: flagged to the coordinator because of T253).
  - The background reads --wallpaper PATH (before --) or ROUGE_WALLPAPER, draws it cover over its plain color, and draws the gradient when none is given or it fails.
  - Test wallpaper wallpaper-5k.png (49 KB) made by our script in rouge-de-ts; the other pictures came out byte-identical.
  - Pushed 4047953f [skip ci]; remote run 20261219-101100-8f34 (shell part with the new wallpaper check), read by 10:40 UTC.
- 2026-12-19T11:10Z Main's kit run is red on a timing check since the element landed, and the cause is not yet known.
  - Run 50475401310 (4e4231d0) failed canvas.switch on x86_64 (the Panning entry's first visit, 6.56 frames) and one first-frame sample on arm64;
  - on a rerun x86_64 passed (4.02) and arm64 failed canvas.switch (6.15). The run on the element alone (f57621ff) had passed (4.88, 4.61).
  - Control by the coordinator: the conformance job of a green run from before the element (a95dccb6), rerun at 11:00 UTC on unchanged code, gave a median of 1.455 frames against 1.145 that morning and a worst of 4.72 against 3.87:
  - the runners are about a quarter slower than this morning, which explains part and not 6 to 7 frames.
  - The agent measures with and without the Images entries (ten runs each) before any fix; raising the limit is not the fix.
- 2026-12-19T11:15Z Missed: from 10:12 I was in one call building the VM payload (git archive, npm ci and the background's bundle in rouge-de-ts through the shared lock, 15-minute timeout) that had not returned when it was stopped at about 11:16;
  - before it the remote shell part on 4d420274 passed (shell.background-wallpaper exact colors) and the follow-up run 50474538234 was being polled in the background. No more calls over 10 minutes.
  - Now on main's red canvas.switch.
- 2026-12-19T11:16Z 11:17 UTC: main's red canvas.switch.
  - Merged origin/main. Measuring on the remote machine (run 20261219-111629-c0d3): the check's own switch_measure 20 times in one session, alternating with and without apps/canvas/entries/images.canvas.tsx, each switch's frames and press time and the image traces with times (tests/bench/images_ab.py).
  - Read in calls of at most 5 minutes; expected about 25 minutes, end bound 12:00 UTC. Limit: 6 frames a switch (SWITCH_BUDGET_FRAMES).
- 2026-12-19T11:17Z Before the element, from main's conformance logs: Panning's judged first visit 3.65/4.14 frames on a95dccb6 (08:41) and 5.14/5.18 on 3ea9dbe1 (09:17, no image code), its assistive visit 6.01 there (over the 6-frame limit, a REPORT line);
  - React's render of Panning 27-31 ms at 08:41 against 40-48 ms at 09:17 on the same entries: JavaScript time on slower runners. With the element: 4.88/4.28 (f57621ff), 5.01/4.02 (4e4231d0).
  - A/B on the remote still running.
- 2026-12-19T11:28Z 11:28: A/B run 20261219-111629-c0d3 still running (20 switch measurements of about a minute each).
  - Meanwhile found: on native the renderer's decoder holds a picture weakly and checks it is still wanted, but our entries (and so the handles) are only forgotten when a decode wakes us, so a decode whose element has gone is never cancelled;
  - prune() after each view build written (not pushed), to be judged by the numbers.
- 2026-12-19T11:31Z 11:32 A/B result (remote, 18 CPUs, same commit 21ac8080, 10 runs each, alternating): the Images group is innocent.
  - In the visiting order Panning is switch 38 of 46 and the Images entries 39-45, after it, so its first visit comes before any picture is asked for; its predecessor is Glide with and without the group.
  - Panning first visit: with 2.86 mean (max 3.28), without 2.68 (max 2.82); second visit (after the Images entries' decodes): with 2.69, without 2.75.
  - No late switch in 20 runs; run medians 1.10 with, 1.23 without; others_cores 0.01-0.02.
  - On the CI runners Panning was already 5.14/5.18 frames on 3ea9dbe1 before the element, its React render 27-31 ms at 08:41 and 40-48 ms at 09:17 on the same code:
  - runner speed on an entry within a frame of its 6-frame limit. first-frame.entries was not in these runs (canvas.switch only), so nothing to say on the 10,000-row sample.
  - A real but separate defect found on the way: a decode whose element has gone was not cancelled (entries dropped only on a wake); prune() after each view build, verifying now.
- 2026-12-19T11:32Z 11:34: prune checked on the remote (run 20261219-113144-b7fb: images part 10 of 10).
  - Asked the workflow for a run of the head 5076badc (main merged, onError kinds, one settle timer, the wallpaper, prune), read every 3 minutes in short calls until 12:05 UTC.
- 2026-12-19T11:45Z For the weekly performance review: Panning's first visit (entries/scrolling.canvas.tsx#Panning) costs about 39 ms of React render and 3,306 operations in one batch (1,667 elements built);
  - that is why it sits within a frame of canvas.switch's 6-frame limit on CI runners. A candidate for a cut; not worked on now.
- 2026-12-19T11:50Z 11:51: the 5076badc workflow run (50482193739) still running.
  - Guard written and pushed [skip ci] at 47ae7889:
  - tests/lib/speed.mjs (a JS loop and one React render of a fixed 1,500-element tree, medians of seven),
  - tests/conformance/speed.py (ratio to speed-reference.json per architecture; canvas.switch UNJUDGED over 1.3; ratio printed in canvas.switch, its assistive REPORT, the first-visit REPORTs and REPORT runner.speed), docs/ci.md 'Unjudged by speed'.
  - Margin from the day's jobs replayed with Panning's render as the gauge: judged and passing at 1.00, 1.24, 1.26; passing and failing alike at 1.41-2.11 (the two reds 1.45 and 2.11).
  - Reference figures still empty (no runner measured yet); remote run 20261219-115047-ac2c proves both paths, read by 12:05.
- 2026-12-19T11:54Z 11:55 where things stand: run 50482193739 on 5076badc failed one thing, a section-order rule in apps/shell-background/src/main.tsx (Constants after Style), fixed in 9f2d9e81;
  - everything else green on arm64, conformance included. Guard proven on the remote (run 20261219-115241-fbc1): workload's React render 4.72-5.06 ms on that machine;
  - with a reference of 1 ms canvas.switch printed UNJUDGED with ratio 5.06, without a reference it is judged as before.
  - The workload's React part first measured nothing (React 19's test renderer needs act); fixed.
  - Started a run of 9f2d9e81 on both architectures (ci all) to read each runner's workload figure with Panning's render beside it, from which the reference figures are set;
  - read every 3 minutes until 12:20 UTC.
- 2026-12-19T12:15Z 12:16: run 50484093883 on 9f2d9e81 green on both architectures and macOS (all follow-ups, the wallpaper, prune, the guard without figures). Its workload figures: arm64 19.89 ms, x86_64 13.36 ms;
  - Panning's judged render 44.09 and 32.74 ms against the morning's 27.09 and 25.02, so reference figures 12.2 and 10.2 ms (that run would be 1.63 and 1.31: unjudged).
  - Pushed f412dae3 with the figures, run 50486100369 on both architectures, read every 3 minutes until 12:40 UTC.
- 2026-12-19T12:37Z 12:39: run 50486100369 on f412dae3: the guard worked on both runners: arm64 ratio 0.92 (Panning render 27.61 ms, the morning's), judged, PASS worst 3.75;
  - x86_64 ratio 1.62 (Panning 53.86 ms), worst 6.15, UNJUDGED with the ratio instead of failing.
  - The run failed one check of mine on arm64: images.one-source-one-size-one-picture missed im-cover's trace line because the app's console.error and the backend's eprintln interleaved on one stderr and split the line (the line shows im-cover on picture 231, the same as im-same: right).
  - Fixed in 43785b06 (the app's events to a file of their own); remote run 20261219-123657-6013 runs the images part six times.
- 2026-12-19T12:38Z 12:41: remote run 20261219-123657-6013: the images part passed six times of six with the events file.
  - Asked for a run of 43785b06 on both architectures and macOS (ci all), read every 3 minutes until 13:05 UTC.
- 2026-12-19T13:04Z 13:05: run 50488306470 on 43785b06 green on arm64, x86_64 and macOS.
  - Branch ready for landing: follow-ups (onError kinds, one settle timer), prune of decodes whose element has gone, the wallpaper commits, the speed guard with reference figures, and the images check's events file.
- 2026-12-19T13:05Z On main as 3424b0ef (branch kit/t252 at 43785b06, run 50488306470 green on arm64, x86_64 and macOS):
  - onError's kinds, decodes of removed elements dropped, one pending wake during a resize, the background's wallpaper from a file,
  - and the speed guard on canvas.switch (ratio over 1.3 against a stored reference prints UNJUDGED; in that run arm64 at 1.08 was judged and passed at 4.9 frames, x86_64 at 1.62 was unjudged).
  - Read by the coordinator: the guard's code and its reference file.
  - Open: the references come from one run per architecture and x86_64 read 1.62 twice, so either its runners are steadily slow today or its figure is too low: for the weekly performance review.
  - Not yet: the wallpaper on our image in a VM; first-frame.entries shares the weakness and is not under the rule.
- 2026-12-19T13:46Z 13:52: pushed 9f41fc96 on kit/t252 (main merged): canvas.switch judged first, a pass is PASS on any runner, only a would-be failure on a slow or loaded runner is UNJUDGED;
  - docs/ci.md and the replay (9 of the day's 11 jobs judged, all passes; the two would-be failures unjudged). Run read by a background waiter into build/t252/run-9f41.log until 14:20.
- 2026-12-19T13:48Z 13:48: VM proof started (bound 14:28): mac-vm-kit stopped, free;
  - fetching the arm64 native module of run 50488306470 and building the background's bundle, each in the background with output under build/t252/.
- 2026-12-19T13:50Z 14:00: VM up (mac-vm-kit, 16 s to SSH).
  - Its image is older than T253: the compositor has --shell but no shell.d, so the declaration path cannot be shown on this disk without remaking it (not done: the disk is shared).
  - Going on with --shell starting the same command the declaration would; copying the payload (371 MB) to /var/lib/t252 in the VM.
- 2026-12-19T13:51Z VM proof (mac-vm-kit, 1280x800, llvmpipe; VM stopped after): the compositor (--control --shell, its drop-in placed after rouge-session's, since this image predates shell.d) started the background piece with --wallpaper wallpaper-5k.png.
  - Decoded once at screen size (held [1280, 800]).
  - Compositor ready to first frame shown 922 ms, to the wallpaper drawn 968 ms (the picture arrived 46 ms after the first frame), against the gradient's 829 ms.
  - Node resident 298 MB (peak 334 MB), against 291 MB with the gradient. The compositor's own picture (control socket, 1280x800): left [39,100,108], right [212,162,91], the 5K picture's cover crop.
  - Not shown: the start from a shell.d declaration; the disk's image is older than T253 and was not remade (shared disk).
- 2026-12-19T14:08Z Run 50494821487 on 9f41fc96 (kit/t252, arm64): passed, 7 of 7 jobs. runner.speed ratio 1.08; PASS canvas.switch (median 1.44, worst 4.9 frames, speed_ratio in the line);
  - the assistive REPORT carries the ratio. x86_64 not run (no [x86_64] in the message); the unjudged path was not exercised by this run (normal ratio).
- 2026-12-19T14:09Z The guard's correction is on main as 24faa758 (kit/t252 at 9f41fc96, run 50494821487 green, ratio 1.08, canvas.switch PASS at 4.9 frames): judged first, unjudged only when it would fail on a loaded or slow machine.
  - The wallpaper in a VM of our image, by the agent: the 5K test picture drawn cover on a 1280x800 screen by the background piece under our compositor, decoded once at screen size;
  - first frame 922 ms after the compositor was ready (gradient: 829 ms), the wallpaper 46 ms later; the app's resident memory 298 MB (gradient: 291 MB).
  - Started with the compositor's --shell option, not from a declaration: that VM's disk holds an image older than the declarations;
  - the start from a declaration with the wallpaper rides on T257's last stage.
- 2026-12-19T14:09Z checked: The desktop's background draws a wallpaper from a file with it, scaled to cover, on our image in a VM; memory and time to first frame against the gradient stated.
- 2026-12-19T14:09Z checked: Checked by the coordinator and on main.
- 2026-12-19T14:09Z done

## Result

The framework has an Image element:
- a picture from a file or from bytes,
- four fits and nine alignments,
- a label or a decorative mark,
- decoded off the frame's path at the size drawn,
- a failure reported by kind,
- shown in the inspect interface,
- with canvas entries,
- behaviour checks and docs (kit/docs/images.md).

The desktop's background draws a wallpaper from a file with it, cover;

seen by the coordinator in a picture from the compositor's own output in a VM of our image (a 5K picture decoded once at screen size, 46 ms after the first frame, 7 MB more resident memory than the gradient).

On main as f57621ff, 3424b0ef and 24faa758.

Found on the way and fixed: main's canvas.switch check failing on slow hosted runners; it is now judged against the runner's measured speed, and a would-be failure on a slow runner is unjudged.

Not done here: the background started from a declaration with a wallpaper on the image (T257's last stage), a setting for which wallpaper, and the two reference figures of the speed guard, which come from one run each (weekly performance review).
