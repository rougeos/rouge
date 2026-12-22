---
id: T258
title: Framework: pictures rendered off screen for the compositor's painter (frames, shadows, cursors)
status: done
owner: framework agent
area: kit
created: 2026-12-19
updated: 2026-12-22T00:15Z
---

## Goal

The compositor's window frames, shadows, corner masks and pointer pictures are painted by a shell process of ours, the painter, with the framework's renderer, and handed to the compositor as small pictures (the design in desktop/compositor/docs/window-frames.md, 'Stage 2 in detail'; task T120).

The framework cannot do the painter's half today: a kit app renders one window or one shell surface.

This task adds what the painter needs and nothing more:
- a kit app with nothing on screen renders a given tree at a given size, scale and appearance off screen and gets its pixels back in memory (in TSX something like renderPicture(tree, { width, height, scale, appearance }), with its Rust twin described), several at once;
- and the client side of the painter's protocol in the Linux backend, so that the painter app answers each request with a tree.

Drawn with the CPU painter if that keeps the process well under 100 MB (the background's process takes 291 MB on the software GPU): measured.

Then the painter app itself in our look (title bar parts, the three buttons in their states, the shadow, the corner mask, a title; cursors later, T106).

Nothing of the renderer or of the protocol in what the app writes.

## Done when

- [x] A short proposal of the interface and of where the protocol's client side lives, read by the coordinator before the build.
- [ ] Off-screen pictures in the framework: unit tests, a behaviour check that reads the pixels of two trees rendered at two scales, memory and time for a picture stated.
- [ ] The painter app answers the compositor's requests; under our compositor in the workflow's headless check a window gets its frame's pieces from it, and the painter killed changes nothing on screen.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-19T13:05Z assigned: framework agent
- 2026-12-19T13:05Z started
- 2026-12-19T13:45Z 13:48: since 13:06 I read the compositor's Stage 2 design and the painter protocol, started a read-only agent on the renderer's off-screen paths (still running), and prepared the VM payload under build/t252/payload;
  - the last call (gh run download of kit-bin-ARM64 and the background's bundle in rouge-de-ts, run in parallel with & in one foreground command) waited on a permission prompt and was rejected;
  - I will not run such a combined background command again. From now on anything that may take over two minutes runs in the background with its output in build/ and is read in short calls.
- 2026-12-19T13:48Z Proposal pushed on kit/t258: kit/docs/proposals/offscreen-pictures.md. CPU path (cpu_boot) without a GPU device, one picture at a time, a small fork patch to be written first;
  - open points: the patch's exact form, whether the shadow and title pass needs_gpu, memory and times are estimates to measure at stage 1. Nothing built; waiting for the coordinator's answer.
- 2026-12-19T14:09Z checked: A short proposal of the interface and of where the protocol's client side lives, read by the coordinator before the build.
- 2026-12-19T14:09Z The proposal (kit/docs/proposals/offscreen-pictures.md, kit/t258 at 096dd7a8) is read and agreed by the coordinator: renderPicture(tree, size, scale, appearance) and painter.serve(set, request => tree) with Rust twins;
  - one picture at a time on one off-screen runtime; the renderer's CPU path with no GPU device, so the painter does not cost a GPU process (60 to 80 MB expected, to be measured);
  - the painter protocol's client in the backend only; four stages. Rulings: the backend names the Wayland client crates directly;
  - the fork change comes first as a patch file for the coordinator; the shadow is settled by what the CPU path can draw, and the painter does not fall back to the GPU without the coordinator's word;
  - off-screen pictures work on macOS too, and the frame's pieces get canvas entries so that the owner can review the look natively.
- 2026-12-19T14:09Z Proposal agreed; stage 1 started on kit/t258: the fork patch first (kit/patches/rune/proposed/offscreen-cpu.patch), read in build/rune-fork (read only).
- 2026-12-19T14:12Z Fork patch written: kit/patches/rune/proposed/offscreen-cpu.patch (pushed on kit/t258, 1a).
  - One public method, Runtime::paint_on_cpu(painter, size, pixels) -> Result<Painted, NeedsGpu>, 37 lines in render/cpu_boot.rs; refuses any frame needing the GPU (no silent degrade).
  - Type-checked with kit-backend-rune against a clone of the fork at the pin with the patch applied (OrbStack, heavy lock, 38 s).
  - Waiting on the coordinator to push it and give the pin; building the kit side meanwhile against the local clone.
- 2026-12-19T14:13Z The fork's change is pushed by the coordinator after reading it: one public method, Runtime::paint_on_cpu (37 lines in the renderer's CPU painter file: the step from a windowless runtime's frame to pixels, refusing a frame that needs the GPU), fork commit e997ebc3f on ec0203aa, tag pin-2026-12-19b.
- 2026-12-19T14:14Z Pin moved on kit/t258 (committed, not yet pushed; goes with stage 1's first push): twelve lines of kit/Cargo.toml to e997ebc3 (pin-2026-12-19b), cargo update -p rune (34 lines of the lock, revs only), README entry, patch file out of proposed/.
- 2026-12-19T14:19Z Stage 1 pushed on kit/t258 (025b6480, with the pin at 3bb95a36):
  - core picture module (spec, failures, queue of 64, record of 16, PNG), backend picture.rs (one thread, fresh state and windowless runtime on the CPU painter, paint_on_cpu, no GPU fallback),
  - napi renderPicture with a deferred promise (no Node pool thread waits), React renderPicture/PictureError, inspect pictures, behaviour part pictures (shard 2) with the bench.
  - Type-checked in OrbStack; core tests 3/3. Workflow run and a remote run next.
- 2026-12-19T14:22Z Remote run 20261219-141922-4db8 (kit/t258 025b6480, arm64):
  - pictures part passed 15 of 15. CPU painter draws all four frame pieces, none needsGpu:
  - shadow-window around a 12-radius box (400x280 px, 1.9 ms; the shadow is drawn, seen in the PNG), 13 pt semibold title at scale 2 (600x56, 1.1 ms), rounded bar with 1 px border (0.6 ms), button disc (0.4 ms).
  - Bench, a node process with no window: title 2048x128 first 9.7 ms, median 1.03, worst 1.38; shadow 512x512 first 1.9, median 1.84, worst 2.2;
  - resident 65 MB before the first picture, 129 MB after (over the 60-80 MB estimate). busy: 4 of 70 refused. Workflow run being read by one waiter (build/t258/run.log).
- 2026-12-19T14:25Z A second fork change pushed by the coordinator after reading it:
  - credentials::scoped_headless (10 lines: a closure run under the renderer's own per-thread headless guard, so that an app with windows that renders a picture is not marked headless for good, which would silence its dialogs, notifications and audio and swap its credentials store),
  - fork commit 51400f37a, tag pin-2026-12-19c.
  - Stage 1's findings so far, from the agent: the CPU path draws our shadow, a 13 pt title at scale 2, the bordered bar and the disc with no need of the GPU;
  - a 2048x128 title in 1.0 ms warm and 9.7 ms first, a 512x512 shadow in 1.8 ms;
  - resident memory 65 MB before the first picture and 101 MB after, then growing about 76 KB a picture: a leak being looked for.
- 2026-12-21T00:42Z Resumed after the usage-limit stop (2026-12-19 14:30 to 2026-12-21 00:45 UTC).
  - Nothing left behind: no waiter, bench or lock holder of mine on the Mac, the heavy lock holds no job of mine, my five remote runs of 12-19 have all ended (the last, 20261219-142943-e20d, failed only pictures.busy: with the runtime kept, pictures are too quick for 70 to queue).
  - The README entries for both patches are complete. Next: a busy check that does not depend on speed, the leak measured with a GC before each sample, merge origin/main, one run.
- 2026-12-21T00:43Z Pushed deb4f6f8 on kit/t258 (origin/main merged at 4bb4b182; pin 51400f37): busy checked behind a slow picture; bench memory after a full GC over 1,000 pictures.
  - Workflow run and remote run 20261221-004336-4a0e started, one waiter each, bounded.
- 2026-12-21T00:44Z Leak measured (remote 20261221-004420-35af, memory after a full GC with the native buffers' finalizers drained): resident 65.1 MB before, 98.9 MB after the first picture, 120 MB after the first shadow;
  - over 1,000 more titles 120, 131, 125, 125, 151, 137, 152, 152, 152, 152 MB: up and down to a plateau of 151.7-151.8 MB from 700 to 1,000 (0.4 KB a picture, noise).
  - JS heap 6 MB, JS external 3 MB: the rest is native and not growing.
  - The earlier 76 KB a picture was the CPU painter made per picture (its thread pool never given back), fixed by keeping one runtime and one painter.
  - Checking whether the non-monotonic step to 152 MB is glibc's allocator keeping freed pixel buffers (run with MALLOC_MMAP_THRESHOLD_=131072, 20261221-004446-ab34).
- 2026-12-21T00:45Z Allocator check (remote 20261221-004446-ab34, MALLOC_MMAP_THRESHOLD_=131072): 101 MB after the first picture, then 101 to 109 MB over 1,000, flat from 400 on: the 152 MB plateau is glibc keeping the arena of the freed 1 MB pixel buffers, not a leak.
  - First picture's 34 MB (KIT_PICTURE_TRACE): 9 module and React, 6 runtime, 0.4 painter, 16 frames (fonts, glyph atlas), 2 paint. Pushed 0a26647d (docs), which starts the run on the final head.
- 2026-12-21T00:47Z Run 50703052045 started on 0a26647d (ci all: arm64, x86_64, macOS; it replaced 50702741426 on deb4f6f8).
  - One waiter (the branch's latest run, every 150 s, bounded to about 02:00 UTC) into build/t258/run2.log.
- 2026-12-21T01:20Z Run 50703052045 on 0a26647d (kit/t258, ci all): passed, every job on arm64, x86_64 and macOS. The pictures part, 15 of 15 on both architectures.
  - CPU path drew all four frame pieces on both (none needsGpu).
  - Bench, memory after a full GC: arm64 66.1 MB before, 95.8 after the first picture, then 118, 116, 121, 121, 148.1, 148.3, 148.4, 148.4, 148.4, 148.5 MB every 100 of 1,000;
  - x86_64 55.0, 85.6, then 102 to 142.8 and 142.8 to 143.4 over the last 600. JS heap 6 MB and external 3 MB on both.
  - What is left after the allocator's step is under 1 KB a picture (arm64 0.7, x86_64 1.1 over the last 600), native, not located. Stage 1 ready for the coordinator's reading; stage 2 not started.
- 2026-12-21T01:20Z Stage 1 is on main as 7451847a (kit/t258 at 0a26647d, run 50703052045 green on arm64, x86_64 and macOS, read by the coordinator with the backend's picture code). renderPicture on the CPU painter:
  - the four frame pieces drawn without the GPU (shadow 400x280 in 8.3 ms on a hosted arm64 runner, a 13 pt title at scale 2 in 1.7 ms);
  - 66 MB before the first picture and 96 MB after it; the 76 KB a picture was a painter per picture whose threads were never given back, fixed by keeping one runtime and one painter;
  - the rise to about 148 MB over 1,000 one-megabyte pictures is the allocator keeping freed buffers (101 to 109 MB with a lower mmap threshold);
  - about 1 KB a picture still grows on the native side, not found.
  - Open for stage 2: the kept runtime is dropped after a panic; the module's header comment says a fresh runtime per picture, which is no longer so; the residual growth located.
- 2026-12-21T01:21Z Stage 2 started on kit/t258 (origin/main merged, stage 1 on main as 7451847a).
  - First: the three fixes (drop the kept runtime after a panic, the header comment, the trace's page size and the bench's slope), then one bounded hour on the residual, then the painter's client.
- 2026-12-21T01:22Z Fixes pushed [skip ci] (panic drops the kept runtime, with its check; VmRSS; slope over the last half).
  - Residual experiment, bounded to 02:30 UTC: remote runs 20261221-012225-9170 (ids as now) and 20261221-012227-7ed1 (KIT_PICTURE_SAME_IDS=1: every picture's nodes numbered from 1, an experiment that will not land).
- 2026-12-21T01:26Z Residual, settled within the hour: remote runs 20261221-012225-9170 (ids as now) and 20261221-012227-7ed1 (every picture's nodes numbered from 1).
  - Over the last 500 of 1,000 pictures, after the allocator's step: -2.78 KB a picture with new ids, +1.12 with the same ids; both within the noise of one sample a 100 (a few MB).
  - So there is no per-id state to find and no residual leak measurable: the 0.7 to 1.1 KB of stage 1 was the allocator's step (about 18 MB at roughly picture 400 to 500) spread over a slope taken from picture 100 to 1,000.
  - The experiment is removed. The panic check passed on both: the panicked picture failed as failed, one runtime dropped, two made, the next picture whole.
  - First picture's steps by VmRSS: start 75.5 MB, runtime 81.7, painter 82.2, frames 98.3, painted 99.9.
- 2026-12-21T01:33Z Stage 2 code pushed [skip ci] at 70f1e759:
  - core's painter types (kit_core::painter: Piece, Request, Answer, Event; two failure kinds overBound and badNumbers),
  - the Linux backend's client of the compositor's painter protocol (painter.rs; the protocol's rules kept on our side: bounds, a and b, set names, hellos in 11 s),
  - node-host's painterServe/painterSet/painterAnswer,
  - React's painter.serve and painter.use,
  - and a check part 'painter' (shard 2) that starts our compositor headless with the test painter as its shell process and reads pieces back at scale 1 and 2.
  - First remote run: 20261221-013330-34fc (the compositor built in the run's container).
- 2026-12-21T01:35Z Workflow change ready locally, not pushed: a compositor (arm64) job (our compositor built on the hosted image, about 2 min, artifact to behaviour-2), gated by the plan's new painter list on branches;
  - told the coordinator and waiting for its word.
  - The remote cannot build the compositor (no dev packages, no root in its container), so the first end-to-end run of the painter part is in the build machine through the heavy lock: compositor built in 34 s, the native module building.
- 2026-12-21T01:36Z Pushed 7859d18c with the workflow change (the coordinator's word, after the base system's coordinator had none against it): the compositor (arm64) job; on main always.
  - Without the binary the painter part prints UNJUDGED (listed in the summary, never a pass); on main the workflow leaves a 'required' marker, and a missing binary is a FAIL.
  - For the weekly review: the remote's container has /etc/sudoers.d/ci world-writable (kit/tests/ci/setup-fedora.sh writes it with the shell's umask), so sudo refuses it and asks for a password;
  - the fix is install -m 0440. Left alone here: changing that script rebuilds the prepared images.
- 2026-12-21T01:42Z The painter part passed 22 of 22 in the build machine, against our compositor (headless, pixman) at scale 1 and 2: set named; bar's red edge 1 row deep at 1, 2 rows at 2, then blue;
  - dark bar navy; three buttons' colors; title ink 478 and 534 pixels on white;
  - cursor; shadow refused on our side as badNumbers and a throwing paint answered failed, the painter still the one started and no protocol error; second set switched to (6 pieces);
  - fifth set in 11 s refused on our side. The painter process: 102 to 103 MB resident after these pieces.
  - Fixes from that run pushed as c85ffe72 (the first workflow run, 50708619718, carried those faults and is replaced).
- 2026-12-21T02:03Z Run 50709262190 (c85ffe72): every job passed but unit-pictures on both architectures, whose only failure was the component structure test (the test painter's props outside a Props section). behaviour-2 arm64: the painter part 22 of 22 against our compositor (compositor job 1m28s);
  - x86_64 printed UNJUDGED (no compositor there). The painter process 96.6 MB resident at scale 1 and 96.7 at scale 2 after its pieces.
  - Fixed, and the 'required' marker limited to arm64 on main (x86_64 has no compositor job); pushed b34b3360, new run.
- 2026-12-21T02:24Z Stage 2 run 50711541980 (b34b3360) passed every job on both architectures, the compositor job included (1m54s).
  - Painter part on arm64: 22 of 22; the painter process 97.8 MB resident at scale 1, 96.2 MB at scale 2. Diff against main: 27 files, +1456 -31. Ready for the coordinator's reading.
- 2026-12-21T02:25Z Stage 3 started: plan and three questions to the coordinator (the compositor's frame geometry against the design's, the shadow's 48 pt reach against shadow-window's ~104, the appearance always light and the lights' group hover).
  - Building the parts that do not depend on them: kit/apps/shell-painter and the canvas entry.
- 2026-12-21T02:26Z Stage 2 landed on main as b79bffce (run 50711541980 green on both architectures and macOS, read by the coordinator; the painter part 22 of 22 at scale 1 and 2 against our compositor, built by the workflow's new arm64 job).
  - Stage 3 agreed with three rulings: the frame's geometry is the design's and the compositor changes its constants after the fullscreen round;
  - the shadow is the token's own, so the compositor raises its reach and the shadow piece's bound, and until then the client refuses it and the compositor draws its built-in one;
  - the lights' group hover is the compositor's to send.
- 2026-12-21T02:26Z Rulings received (geometry: the design's, changed in the compositor by its agent; shadow: the token's own, the compositor's reach limit raised later, until then refused here as badNumbers; group hover: the compositor's). origin/main merged (stage 2 on main as b79bffce).
  - Launcher: a declaration field kit.hasSurfaces (false: an app that draws nothing, run with no drawing loop so that the shell's connection stays the painter's), with its tests.
- 2026-12-21T02:42Z Stage 3: kit/apps/shell-painter (io.rouge.Painter, kit.hasSurfaces false) paints bars, controls, titles, shadows and corner masks from WindowControl and WindowTitle (taken out of windowFrame.tsx, which now uses them) and the window shadow tokens;
  - cursors answered failed (T106). painter.shadowReach reads the reach from the compiled token: light 104 active / 22 inactive, dark 59 / 24 points.
  - Found and fixed on the way: a batch made only to be read gave out shared style ids the backend never learned (the next piece failed 'style 13 is not defined'); batchOf's isRead keeps them inline.
  - Painter part, locally in the build machine: the real app's checks pass at scale 1 and 2 (bar edge and line, the controls' steps, the title, the mask, the active shadow refused as badNumbers and painted when asked large enough, the cursor refused);
  - the app's painter resident at about 108-110 MB.
- 2026-12-21T02:50Z Found with the canvas entry: renderPicture asked from a useEffect (while React commits) returns a fully transparent picture, because the picture's own render cannot run inside another root's commit, silently.
  - New pictures check case 'from-an-effect' written first and seen failing in the build machine (pictures.from-an-effect-colors: every pixel 0,0,0,0; the 16 other pictures checks pass).
  - Fixing in renderPicture and batchOf.
- 2026-12-21T02:56Z Stage 3 pushed as c252d178 on kit/t258; workflow run 50717547181 (arm64, x86_64 and macOS jobs, and the compositor for the painter part).
  - Locally in the build machine before the push: the painter part all PASS at scale 1 and 2 (test painter and the app), the pictures part all PASS with the new from-an-effect case, typecheck, structure, CLI and lock checks pass.
  - Memory: the app's painter resident 108.5-109.9 MB with glibc defaults, 109.0 MB with MALLOC_MMAP_THRESHOLD_=65536 (no gain).
- 2026-12-21T03:14Z Stage 3 run 50717547181 (c252d178) passed every job on arm64 and x86_64, macOS compile included.
  - Painter part on arm64: the test painter's 22 checks and the app's 16 checks passed (scale 1 and 2), and the new pictures.from-an-effect checks passed.
  - Painter resident size in CI: the test painter 97-98 MB; the app 101-102 MB with glibc defaults and 102.9 MB with MALLOC_MMAP_THRESHOLD_=65536, so the setting brings nothing.
  - Reported to the coordinator.
- 2026-12-21T03:15Z Stage 3 (the painter as an app, kit/apps/shell-painter; WindowControl and WindowTitle shared with the app frame; kit.hasSurfaces; painter.shadowReach; two faults fixed: unsent style ids from a read-only batch, a blank picture asked from an effect) is on main as a2c42b2a (kit/t258 at c252d178, run 50717547181 green on arm64, x86_64, macOS and the compositor job, read by the coordinator; the reconciler, picture and launcher changes read).
  - Measured by the agent: the largest shadow is the light active one, reach 104 pt (489 px square at scale 2), so a reach limit of 112 covers all and the 512 px bound holds scale 2. Memory: 101 to 102 MB resident for the real painter;
  - the malloc threshold brings nothing.
- 2026-12-21T03:19Z Stage 4 (the painter's memory) deferred by the coordinator: about 100 MB resident for a painter that stays is accepted for now (CI: test painter 97-98 MB, the app 101-102 MB; MALLOC_MMAP_THRESHOLD_=65536 brings nothing, 102.9 MB);
  - a painter that exits when idle and is started on demand (about 34 MB, 9-18 ms a start) is noted for the weekly performance review, not built, since it only makes an existing brick better.
- 2026-12-21T03:25Z Shape protocol, framework half (branch kit/t258-shape): plan approved by the coordinator.
  - Renderer patch rune::wayland_toplevel() written (kit/patches/rune/proposed/wayland-toplevel.patch, 17 lines); type-checking it on Linux against the fork's 64c5dbfc before it is pushed.
  - Canvas entries regrouped under Desktop/Window frame.
- 2026-12-21T03:33Z Shape: renderer pin moved to pin-2026-12-21c (65c4b770, the toplevel patch) on kit/t258-shape;
  - the shape checks (packages/components/test/shape.py, behaviour part 'shape', shard 2) pushed before the implementation, to be seen failing in CI (99b101ff).
- 2026-12-21T03:39Z Shape: framework side written (crates/backend-rune/src/shape.rs: probe bounded at 300 ms on its own connection, closed before the window opens; borderless window on our compositor; region = moves_window nodes less press-taking nodes inside them, the controls node and overlays; controls from the window_controls node; radius from a new window_radius field, WindowFrame gives the rounded-window token).
  - Type-checks on Linux; tsc and the components' unit tests pass. Waiting for the checks-only run (50721926266) to show the checks failing before pushing it.
- 2026-12-21T04:01Z Shape: run 50721926266 (checks only, 99b101ff) shows every shape check failing on arm64 as expected (no shape declared, server frame kept, the stopped window not moved by its bar, no zoom, the app hung behind a silent first connection, no 'shaped' in the window report) and nothing else failing.
  - Implementation pushed (aa74...).
- 2026-12-21T04:24Z Shape: run 50725122934 (8273451e):
  - the stopped-window drags, zoom, re-declare on zoom, probe (silent and answered, closed before the window) and elsewhere checks pass at scale 1 and 2;
  - failures were the check's own (the controls' element has no role so is not in the tree; it settled before the toolbar switch; 'framed' counts a shaped window's shadow), the probe waiting 299 ms of a 300 ms bound, and the Tasks check not knowing the report's new fields.
  - Fixed and pushed.
- 2026-12-21T04:48Z Shape, framework half: run 50727849157 on kit/t258-shape (3f465f08) passed every job, arm64 and x86_64.
  - Shape part on arm64:
  - 41 PASS at scale 1 and 2 (no server frame; radius 18; controls 16/22 large and 14/20 regular with a 52-point element; region = bar less controls, button and search field; re-declared on toolbar size change and on zoom to 1000 points; the SIGSTOPped app moved by a drag in the region at once and after 3.5 s, not by a drag on its button; probe: a silent compositor gives one line after 300 ms and an unshaped window, the probe's connection closed before the window's in both modes; the session's compositor: unchanged).
  - Ready for the coordinator's review; live scale change waits for a compositor test request.
- 2026-12-21T05:04Z Shape: merged origin/main into kit/t258-shape (59c6fdd1, no rebase):
  - main's renderer pin 65f15ce8 (pin-2026-12-21d) taken, with the two wayland deps added to main's lock (resolves with --locked);
  - the patches README keeps both notes;
  - behaviour parts and shard 2 keep shape plus main's animated-number and dialogs (shards.py check: 26 parts in 2 shards).
  - Pushed; reading the run.
- 2026-12-21T05:31Z Shape: run 50732326188 on the first merge (59c6fdd1) passed every job, arm64, x86_64 and the macOS compile. Merged origin/main again for the fullscreen work (54089050): main's pin kept, behaviour lists keep shape plus main's motion-set (shards.py check: 27 parts in 2 shards). Pushed; reading the run.
- 2026-12-21T05:55Z Shape: limit (c), the search field's hole, looked at.
  - The hole was already the field's own rectangle: the test id is on the field itself, and nothing around it takes presses. The field was 452 points wide because the check's test window gave it the bar's free space; the toolbar's canvas and the apps give it 180.
  - So no change in how a hole is taken. The check's app (appWindow.tsx) now gives its search field 180 points, as an app does, and shape.py checks that the field's hole is no wider and that the bar between the title and the field is in the region (search-room). On the earlier run's numbers (452 wide, about 70 points of room) that check fails.
  - Second merge of origin/main for the fullscreen work (4cbf5bf0), then this (c1366db9). Run 50738227845 in progress.
- 2026-12-21T06:11Z Shape: main moved again (f46c7f43); merged clean as 6ce5d8d1 and pushed, replacing run 50738227845. Head 6ce5d8d1 sent to the coordinator; reading its run.
- 2026-12-21T06:41Z Shape: run 50740932460 on 6ce5d8d1 (merged with main f46c7f43) passed.
  - Every deciding job passed: arm64, the macOS compile and the compositor job. x86_64 behaviour-2 was still running when read.
  - Shape part: 47 PASS, no FAIL or UNJUDGED. search-room passes at scale 1 and 2, large, regular and zoomed: the field's hole is 180 wide, and the room between title and field (about 283 pt) is in the region.
  - Head and run sent to the coordinator for landing.
- 2026-12-21T06:42Z The shape branch is on main as e2a5325d, on run 50740932460 read by the coordinator (14 of 14: arm64, x86_64, the macOS compile and the compositor job; the shape part 47 passes). The only conflicts were the two lists of behaviour parts, both sides kept (28 parts in 2 shards).
  - With it our apps state the region that moves their window, their controls' place and their corner radius, so the compositor draws no bar for them.
  - Next for this agent: the spinner kind (8) in our painter, against the compositor agent's branch, then the painter as a piece on the image (T299).
- 2026-12-21T06:43Z Spinner (kind 8, D202) in kit's painter: started on kit/t258-spinner from main (after the shape branch landed as e2a5325d), against the compositor's kit/t120-d202 at cd400a3b.
- 2026-12-21T06:47Z Spinner (kind 8, D202): kit/t258-spinner at c2b40744, with the compositor's kit/t120-d202 merged at cd400a3b.
  - The compositor agent confirmed the form: cell i is i/116 of a turn clockwise from twelve; the wait cursor's 28-unit box fills the cell; always light, state 0; cells 116 to 120 are not read.
  - Backend: kind 8 decoded with its rules (state 0, square, whole cells, at most 1012 px a side; otherwise failed); the request carries phases and columns.
  - Painter app: spinnerPiece and spinnerPhase; the arc is drawn at its phase's angle, not as a turned picture. Canvas entries: Spinner sheet, 1x and 2x.
  - Check, in the painter part: phase 0 and phase 29 sampled on the track's circle; a sheet at the bound painted, and one a cell larger never asked.
  - Pushed; reading the run.
- 2026-12-21T07:14Z Spinner: run 50745733232 on kit/t258-spinner (c2b40744) passed on arm64, including the compositor job and the macOS compile.
  - painter.app.scale-1 and scale-2: spinner-sheet passes. Phase 0 is accent at 60° and grey at 150° and 240°; phase 29 is accent at 150° and grey at 60° and 330°.
  - spinner-bound passes: a 1012 px sheet is painted, and one a cell larger is never asked.
  - Painter resident size is unchanged (102 MB).
  - Reported to the coordinator. The branch carries the compositor's kit/t120-d202 at cd400a3b, so it lands after that one.
- 2026-12-21T07:15Z Spinner: waiting on the compositor's fix round (kit/t120-d202, still at cd400a3b). When it pushes: merge its head once, rerun the painter part, report the head and the run.
  - T299: what the painter element needs was sent to the image agent over agentcom (build, declaration, pins, run-time needs, what to look at in the VM). I answer its questions.
- 2026-12-21T07:27Z Spinner: kit/t120-d202 moved to a312c0dd (its fix round; the protocol XML is unchanged). Merged once into kit/t258-spinner as 70df13b2 and pushed; rerunning the painter part.
- 2026-12-21T07:54Z Spinner: run 50751626664 on 70df13b2 (with kit/t120-d202 at a312c0dd) passed on arm64, the compositor job and the macOS compile.
  - The painter part has 38 passes: spinner-sheet and spinner-bound pass at scale 1 and 2.
  - The run was started with ci painter: a push touching only desktop/compositor starts no kit run.
  - Reported to the coordinator. It lands after kit/t120-d202.
- 2026-12-21T08:13Z Spinner: kit/t120-d202 moved to 1bc3fe9e (its last fix round; the protocol XML and kit are unchanged). Merged once as 72c6a148 and pushed; the painter run was started with ci painter.
- 2026-12-21T08:38Z Spinner: run 50757973732 on 72c6a148 (with kit/t120-d202 at 1bc3fe9e, now on main as b260992b) passed on arm64, the compositor job and the macOS compile.
  - Painter part: 38 passes; spinner-sheet and spinner-bound pass at scale 1 and 2.
  - Sent to the coordinator for landing. Next for this agent: the display scale's control request (T292), when the coordinator brings it.
- 2026-12-21T08:39Z The spinner's sheet (kind 8) is on main as 86c74d7d (kit run 50757973732 on 72c6a148 read by the coordinator: 9 of 9, the painter's 38 checks among them).
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
renderPicture draws a tree off screen on the CPU painter. The painter app answers the compositor's requests for bars, controls, titles, shadows, corner masks and the spinner, checked at scales 1 and 2.
Apps state their shape, so the compositor draws no bar for them.
On main as 7451847a, b79bffce, a2c42b2a, e2a5325d and 86c74d7d.
The painter-killed check runs only with the compositor's test painter. The painter's memory goes to the performance review, and the painter on the image is T299.
