---
id: T042
title: Rebase the renderer fork on upstream (first weekly rebase)
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-21T14:35Z
---

## Goal

The owner (2026-12-16): "Let's make a note to rebase on upstream UI framework at least once a week so that we don't fall behind." (D67, refined.)

On that day the fork's 19 commits sat on an upstream commit of 2026-12-15 and upstream was 1066 commits past it.

The first rebase, following kit/patches/rune/README.md: a new dated branch of the fork with our patches on upstream's head, each patch fixed or dropped with a note, the pin moved, the full suites on Linux and the canvas on macOS.

It starts once the renderer changes in flight have landed (the sidebar batch, the glide, T040), so that nothing is rebased twice. The next one is due a week after this one lands.

## Done when

- [ ] A dated branch of the fork with our patches on upstream's head; patches upstream made unnecessary dropped, each with a note.
- [ ] The pin moved; full suites pass on Linux; the canvas checked on the owner's Mac.
- [ ] The patch notes' upstream base updated; the next weekly rebase created as a task.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:37Z coordinator: for the rebase: the fork's vendored accessibility crates (the three adapters and, since 2026-12-17, the consumer) are carried as published, which is without licence files;
  - add AccessKit's licence texts (MIT OR Apache-2.0) to them in the fork.
- 2026-12-21T10:23Z Owner, 2026-12-21, asked whether 'I'd rather not depend on other repos for our build' (said about the Mac kernel, D193) also means bringing the renderer's source into this repository: 'No that's still good for now.' The renderer stays a fork of our own, pinned by commit, with our changes as commits on it (D67).
- 2026-12-21T10:24Z Started 2026-12-21, on the owner's question ('Have we pulled new changes from rune by the way? Their repo moves fast.'). Measured: our fork's base is an upstream commit of 2026-12-14; upstream's head is 2,561 commits past it today. Nothing has been pulled since the fork was made: the first weekly rebase was left queued behind renderer changes in flight, which is the coordinator's miss.
  - The owner, the same minute: 'We need to make sure we have a strong anti-regression test suite for our changes by the way, as they may break some of them as they make changes.'
  - So the rebase has a second part: for each patch we carry, the check of ours that fails when the patch's behavior is gone, in a table beside the patch notes; a patch with no such check gets one before the rebase is trusted.
- 2026-12-21T10:24Z started
- 2026-12-21T10:25Z Fork cloned. Upstream head at the start of the rebase: 3df7625150d05d5b8a1f9b7b5abf056893e9d7f5 (2026-12-21, 2,563 commits past our base 2276b3de).
  - Our fork's patched (3c837460) carries 42 commits on the base.
  - Part 1 first: the table of which check of ours proves each patch.
- 2026-12-21T10:26Z Owner, 2026-12-21: 'Let's also be critical of what they've changed. If it goes in directions that conflict with the project, we might decide to fork at some point.'
  - So each rebase carries a third part: a reading of where upstream went since our base, judged against this project's needs, with a plain verdict (follow, follow with care, or the case for a hard fork and what it would cost). It becomes a step of the rebase in the patches' README, so that every weekly rebase does it.
- 2026-12-21T10:27Z Owner, 2026-12-21: 'You can bring the results in a blocked task so that it's in my inbox.' So when the reading of upstream's direction is done, the coordinator puts it in the owner's inbox as a question on a task (the verdict, the evidence in short lines, and the choices: follow, follow with care, or look at a hard fork), whatever the verdict is.
- 2026-12-21T10:31Z First reading of the rebase's size (git merge-tree, our 42 commits replayed in order, nothing pushed):
  - Upstream head 3df76251: 7 commits apply cleanly, 36 conflict, about 205 conflict blocks.
  - Upstream split its main crate into many (rune-el, rune-runtime, rune-runtime-paint, rune-host, rune-cpu-boot, rune-render-core and -fx; 2026-12-17 and 18), removed every vendored crate (wgpu, winit, naga, parley, accesskit: replaced by its own rune-gpu, rune-window, rune-a11y and others) and dropped rune-render, which kit depends on by name.
  - Intermediate points do not shrink the work: 129 commits past our base (before the move to rune-gpu) 15 conflict (99 blocks); end of 2026-12-16 (484 commits) 25 conflict (168 blocks); from 2026-12-17 on 35 to 36 (about 205).
  - Part 1 (the table of checks) goes on first; the rebase plan goes to the coordinator.
- 2026-12-21T10:31Z Early numbers from the rebase agent (2026-12-21T10:31Z), before any decision: replaying our 42 fork commits on upstream's head, 7 apply cleanly and 36 conflict (about 205 conflict blocks).
  - Upstream reworked its structure on 12-17 and 12-18: its main crate split into about ten; all the vendored crates removed in favor of its own (GPU, windowing, accessibility); the render crate our Cargo file names removed.
  - Rebasing onto an earlier point does not shrink it much: 129 commits past our base, 15 patches conflict; at the end of 12-16, 25; from 12-17 on, 35 to 36.
  - So this is a port of each patch onto a reworked interface, not a replay. The agent finishes the regression table first, then brings a plan patch by patch; the reading of upstream's direction runs alongside.
- 2026-12-21T10:38Z Part 1 method (the coordinator agreed, with four conditions): throwaway branches kit/t042-probe-*, never merged, change only kit/tests/ci/suite.sh's build stage and kit/t042-probe/.
  - Each builds kit against the pinned fork checkout with a batch of patches reverted (git revert) or neutralized, or with kit's call of a patch's option removed, patched in through an uncommitted .cargo/config.toml; then reads which checks fail.
  - A probe never uploads a renderer another branch can use: the build job uploads only when it found no artifact, and renderer.sh find takes artifacts of main or the run's own branch only.
  - Probe B pushed (209ea975, [skip ci]); its build is being checked on the remote machine before a workflow run. It takes away: fork 65f15ce8, ecae9f02, 4ea55727, 7d2a0b9a + 2743f23a (reverted), 3c837460's travel rule (edited back); kit's selection_one_shape, caret cycle, keep_end_in_view, LayerOnly, reveal fade, premultiplied surfaces.
- 2026-12-21T10:42Z Probe runs started (arm64 only, by hand):
  - Probe B, run 50782799180: its build was first checked on the remote machine (compiles, 162 s).
  - Probe A, run 50782851073 (kit/t042-probe-a, on the new checks' commit 2debe776): fork reverts 950b7f0a, da7da3d4, e969bf63, e9b38704, 247f801a, 5ebad690, a1be6a52, 65f15ce8; kit without the corner gradient, the caret's baseline, the blur by size.
  - Probe C on the remote machine (kit-side only, warm builds, one ablation at a time): the scroll physics and its preset's fields, cross_axis_inert, min_lift_speed, free_pan, always_bounce, the four scroll bar commits, presence opt-in.
  - New checks on kit/t042-patch-checks: the conformance suite now runs its single group (the single-context variant, a1be6a52) by default; it was left out since the skeleton. A behaviour part patches (shard 2) checks that present is confirmed by the compositor (950b7f0a).
- 2026-12-21T10:43Z Part 1, first result from the rebase agent: of about 33 patches (42 commits), three had no check of ours (the event loop off the main thread, whose check was written and excluded from every run; the software painter's presentation feedback; a headless scope), four cannot be checked on Linux CI (macOS or GPU only) and get a named check in the macOS test VM as a step of every rebase, and three are unused by the framework and are dropped at the rebase once a run proves it. The rest are being proven by reverting each.
- 2026-12-21T10:51Z accesskit filter: its equivalence test runs nowhere (vendored crate = the renderer's own suite).
  - The renderer never sets AccessKit's hidden flag (only vendored tests do), so on our trees the patched and published filters agree by construction; a mutation probe would prove nothing. Not run.
  - Proposed to the coordinator: an AT-SPI dump comparison (tests/tools/a11y-dump.py) and the assistive group's timings, as a numbered rebase step.
- 2026-12-21T10:53Z port: started on the port.
  - The fork branch patched-2026-12-21 is pushed to rougeos/rune at upstream's head, 3df7625150 (2026-12-21). Our patches go on top of it as new commits, so every push is a fast-forward.
  - Kit branch kit/t042-rebase is pushed early, as [skip ci] commits, because the remote machine builds only pushed branches. kit/t042-patch-checks will be merged into it, not rebased, so nothing is ever force-pushed.
  - First probe: our backend against bare upstream head (none of our patches). cargo check of kit-backend-rune gives 31 errors, and every one of them names an interface that one of our patches adds: ScrollPhysics, set_scroll_physics, Release, CaretCycle, selection_one_shape, sized_blur, linear_gradient_to_corner, presence_opt_in, paint_on_cpu, scoped_headless, wayland_toplevel, overlay and track_ends, ScrollFade::reveal, set_premultiplied, LayerOnly, keep_end_in_view, free_pan.
  - The rest of the backend compiles unchanged against head: wgpu (now rune-gpu, under the same names), the scene shaders, text, images and windows. So upstream's interface has not moved under kit beyond our own patches.
  - Upstream's always_bounce_x/y keeps our patch's names; kit compiles against upstream's version.
  - Every file our patches touch has moved. crates/rune/src/X now lives at crates/rune-{el,runtime,runtime-paint,host}/src/X, at the same inner path. The port remaps the paths and applies each patch with a 3-way merge.
  - a1be6a52 (RUNE_ANY_THREAD) is dropped. Upstream's rune-window no longer enforces the main thread on Unix: unix.any_thread is set but never read outside tests, and only win32 checks it. The conformance group single will prove the drop.
- 2026-12-21T10:59Z Probes so far.
  - Probe D (the three unused patches reverted: release_gain, system_momentum, selection_follows) builds on the remote; its workflow run waits for a probe slot (A and B running).
  - Probe B unit-pictures: checks.button--button fails without the superellipse (ring uneven 1.97 / 1.7), so the continuous corners are proven by a picture check.
  - Probe C (remote, kit-side ablations): the physics preset and its parts fail scroll.replay.*, scroll.mac-list.* and scroll.launch.default as expected; more batches running.
  - New check on kit/t042-patch-checks: a11y.tree-unchanged in the conformance group assistive (the AT-SPI tree of the demo's basics tab against a stored one), asked by the coordinator; the stored tree is being recorded on the remote.
  - Proposed for the board: the upstream Wayland dead-display fix (f61b535cf4) backported to today's base as kit/patches/rune/proposed/wayland-dead-display.patch (the renderer's test files left out).
- 2026-12-21T11:06Z Waiting: the remote machine's two slots are taken (probe C's ablations, about 30 minutes, and another task's job). The recording of the stored accessibility tree has been queued there since 10:53. Probe runs A and B are in their test jobs on the workflow.
- 2026-12-21T11:13Z port: state at fork tip b3806dcfa2 (branch patched-2026-12-21, pushed).
  - Ported: 23 of the 43 patches on 3c837460 (24 commits; one is a fix-up of the presence blur for upstream's transition cache). Ported by hand where upstream moved the code: presence opt-in, Space press, pointer place, caret cycle and baseline, CPU layer blur and blur keep, continuous corners.
  - Dropped: a1be6a52 (any-thread flag; upstream never reads it on Linux).
  - Held: 5c1ddd2d, the Metal libraries, cannot be regenerated here; macOS compiles the WGSL at run time (metal-wgsl-compiler), to be checked on a Mac. The accesskit pair, d68e238b and bb1be371, waits on the drop measurement.
  - Still to port: 94b58ee9, 752c5e70, 64c5dbfc and 30d8d9a9, the scroll family of 12 (78297903 and 6b310427 are drop candidates), then c1e61dbb last.
  - Nothing stuck so far. Space press note: upstream added an opt-in Space-release activation that also reports the press; ours is kept because it presses on key-down.
  - Compile against kit: a remote run on the tip from before the presence fix-up stopped at one rune-el error (sized_blur in the transition cache), now fixed; the next run is queued.
- 2026-12-21T11:16Z port: 752c5e70 (backdrop blur through fading layers, about 800 lines in rune-render) is parked, not ported: upstream split rune-render into rune-render-core and rune-render-fx, and the patch wires into both (14 conflicts, items now across a crate boundary). Nothing of kit's Linux checks or interfaces depends on it (only a doc line in El); it is proven by hand on macOS only. Proposal: port it as its own step once the rest compiles, checked in the macOS VM. Its diff is kept under the gitignored build folder.
- 2026-12-21T11:17Z Probe C (remote, kit-side ablations), first batch: every ablation fails its checks.
  - Physics preset (1a2b6c35, c10f12dc, 6e3aa6d1) off: 38 of 103 scroll checks fail (scroll.replay.*, scroll.mac-list.*, scroll.launch.default, scroll.lift.stays, pan.free).
  - 6e3aa6d1's parts: cubic glide, rubber length, release average and the 20,000 pt/s limit each fail scroll.mac-list.* (flick, pull, past-the-limit).
  - d210d68b off: pan.list-diagonal.locked and .free. 65f15ce8's minimum lift off: scroll.lift.stays. 5132c7ee off: pan.free-curve*, pan.live.free, pan.margin-diagonal. 97a83b24 off: bounce.always, bounce.always.lists.
  - Baseline at the pin: 102 PASS, one KNOWN (T098).
  - Second batch started: the four scroll bar patches and presence opt-in.
- 2026-12-21T11:20Z Ruled on two findings of the patch probes: the caret hung from the baseline is unused since the caret matches the line box (a fourth drop candidate, with the core's 'font' value, at the port); the layer-only start gets a check of its own against our compositor (the existing one passed without the patch).
- 2026-12-21T11:21Z Probes, more results.
  - Probe F (remote): without da7da3d4 the window-edge outline fails at scale 1, 2 and 3; without e969bf63 blur.self.* and blur.cases.layer fail. Both proven.
  - Method note: the picture suite stops at its first failing script (set -e), so a probe that breaks an early picture check hides the later ones; F reran the two scripts batch A never reached.
  - Caret hung from the baseline (fe37b7e2): no check fails without it; since T207 nothing sets --caret-extent: font. Coordinator: a fourth drop candidate, dropped at the port with the core's font value. tokens.md's stale line corrected on Part 1.
  - LayerOnly (ec0203aa): shell.unavailable-exits-69 passes without it. New check patches.layer-only (our compositor, ordinary client, exit 69); probe G runs it with the patch taken away (workflow, with the compositor). Workflow probe runs: A, B, D, G = 4 of 6.
- 2026-12-21T11:31Z port: fork tip 2538886d35 (patched-2026-12-21, pushed). Since b3806dcfa2:
  - ported by hand onto upstream's scroll rework: scroll physics (1a2b6c35), release timestamps (e1d0b2a4), cross_axis_inert (d210d68b), glide helpers (c10f12dc), APPKIT_NATIVE with rubber length and Release::Average (6e3aa6d1), keep_end_in_view (8816a847), selection_one_shape without selection_follows (64c5dbfc)
  - always_bounce (97a83b24): upstream now has El::always_bounce_x/y for touch drags; its API is kept, only our precise trackpad pan part is carried
  - free pan (5132c7ee, ecae9f02, 65f15ce8) as one commit: upstream already steps a pan's coast through the fling's function, so that part of 65f15ce8 is upstream's own; min_lift_speed carried without release_gain
  - dropped by the coordinator's ruling: the caret hung from the baseline (fe37b7e2), reverted on the branch (0c1d5b3e06, no rewrite of a published branch); kit/t042-rebase drops --caret-extent: font from the core with it (3c8345e8)
  - not ported, waiting on probe D: 78297903, 6b310427, 30d8d9a9; held: the accesskit pair, 5c1ddd2d (Metal); parked: 752c5e70
  - next: c1e61dbb (T315 edge fade), then the first full compile; the remote compile check queued at 11:19 is still waiting for a slot (two kit jobs running there)
- 2026-12-21T11:31Z Part 1: the table 'What proves each patch' is written (kit/patches/rune/README.md), with rebase steps 4 to 6 (the accessibility tree, the macOS checks by hand, the reading of upstream).
  - First full run of kit/t042-patch-checks started (arm64, x86_64, macOS, our compositor). It cannot be green yet: the stored accessibility tree is not recorded, because the remote machine's queue has held that job for 25 minutes. The run prints the tree, so it can be stored from its log.
  - Still open: probe C's second batch (scroll bar, presence opt-in), probes D and G on the workflow.
- 2026-12-21T11:33Z port: c1e61dbb (T315 edge fade) ported last (91a388c56d, pushed). All patches up to 3c837460 plus c1e61dbb are now on the fork branch except the held, parked and probe-D ones.
  - waiting on the remote machine: my compile check (queued 11:19) is behind five other kit runs, with two running (one since 11:06); 14 minutes so far. Meanwhile the kit side of the branch (pins, features) goes on without a compile.
- 2026-12-21T11:37Z port: the remote queue, for the bottleneck list:
  - my compile check 20261221-111917-2398 was queued at 11:19 UTC and stopped unrun at 11:34 (15 minutes), on the coordinator's word
  - ahead of it, on two slots: kit/t283-round3 (running since 11:06), kit/t042-probe-c (running since 11:16), kit/t042-patch-checks (queued 11:16), kit/t315-edge-fade (queued 11:17); behind it, by 11:32, five more (t336, t283, three of t292)
  - moved to the workflow: kit/t042-rebase 27869692 pins the fork tip 91a388c5; the lock was moved with cargo update -p rune in an OrbStack machine under the light lock (about 2 minutes), and the run was started by hand (kit/tests/tools/ci macos: arm64 and the macOS compile, no x86_64, which the lock change would otherwise have added)
  - finding: at the new base the lock holds 280 packages, 482 before (upstream carries its own Vulkan, D-Bus and Wayland crates in place of outside ones), which the image's vendored set will follow
- 2026-12-21T11:51Z port: compile rounds on the workflow (kit/t042-rebase, arm64 and the macOS compile):
  - run 50792101900 (fork 91a388c5): rune-runtime, one private method across the crate split (the caret cycle's timing); fixed in bc11faec
  - run 50793121599 (fork bc11faec): rune-runtime compiles; rune-runtime-paint 4 errors (the edge fade's inset, its motion gate and band path; the glide step's decay) and rune-host 1 (wayland_toplevel, now through upstream's wayland_display_ptr); fixed in 7b25bdb0
  - probe D passed with system_momentum, release_gain and selection_follows reverted: the three are dropped (never ported); scroll_trace loses its RELEASE_GAIN line (6d618798)
- 2026-12-21T11:57Z Probes read.
  - D (run 50788566341) passed with system_momentum, release_gain and selection_follows all reverted: the three are unused and are dropped at the port.
  - G (run 50789520412): patches.layer-only FAILS with LayerOnly unused (the background stays up as a window), so ec0203aa is proven.
  - C, second batch, on the remote: each of the four scroll bar patches fails its own scroll-bar checks, and the presence opt-in fails first-frame.entries (all 193 entries) and the settled.* checks.
  - The README's table now has no PENDING row.
  - The Part 1 branch merged main (pin d4eb1a3f) and runs all jobs; the a11y tree's walk now goes on past a method the application's root does not answer (seen on G).
- 2026-12-21T12:04Z The port's first full compile: kit/t042-rebase builds on arm64 and x86_64 Linux (run 50794459437, tests running); the macOS compile fails on one missing feature name, fix ready. 40 of our commits ported in 38, 5 dropped, 2 partly given by upstream, 3 held, 1 parked.
  - Ruled by the coordinator: the four unused features (web browser, web video, PDF preview, the JS bridge) are turned off; three others ride along with features we use. One remote slot for the size, time and memory measurement, only when nobody is queued.
  - The Metal libraries (held patch): without regenerated libraries a changed shader is compiled at run time from the same translator (same picture, slower start; from upstream's source, not yet run). So the gate does not wait for them: the coordinator measures the start time on the Mac before and after, and the regeneration tool is written only if the cost is over about 100 ms. The renderer's own tests are not compiled for this, as everywhere.
- 2026-12-21T12:11Z Waiting, not on my own work:
  - Part 1's run 50794172791 (all jobs, pushed 11:50) has had test jobs queued for a runner since about 12:05; the organization's runners look full.
  - The compile of the proposed Wayland drag-source fix (probe H) is queued on the remote machine behind other kit jobs since 12:04.
  - Added to Part 1 meanwhile: D215's tripwires at the end of the reading, which patches are worth offering upstream, and the Metal libraries' row as the coordinator ruled.
- 2026-12-21T12:14Z The proposed Wayland drag-source fix (kit/patches/rune/proposed/wayland-dead-display.patch, upstream f61b535cf4 taken onto the base) compiles with kit's native module on Linux at the old pin 3c837460 (remote, 168 s warm, peak 6.7 GB). It also applies unchanged to d4eb1a3f and fa381538. Not yet run: it is for the coordinator to carry on patched.
- 2026-12-21T12:15Z port: patched gained fa381538 (blur trail, T283) and b928a1ff (shell appearance, T330): both ported onto patched-2026-12-21, now db06518f (the trail into upstream's finite_or clamps, with the shared transition cache comparing it; the appearance into rune-host). d4eb1a3f and 7a0aeb0b stay unported, as ruled.
  - Features: web-browser, web-video, pdf-preview and jspi off (coordinator's ruling); devtools, terminal-grid and memory-inspect stay on with tooling and desktop-shell, which imply them. The cost is being measured on the remote: run 20261221-121501-f446, two cold builds of the native module (all on, then four off), T042's only remote job.
  - Metal libraries (5c1ddd2d): from the source, a changed shader source never matches a stale library, so macOS compiles it from WGSL at run time (same picture, slower start); the gate does not wait for them (the coordinator's #662).
- 2026-12-21T12:29Z The port's first full arm64 run (50794459437, kit/t042-rebase 6d618798 on the fork's 7b25bdb0) failed, as a first run of a port may: the builds, the compositor, behaviour-1 and all 714 pictures pass; six groups fail:
  - (1) the sidebar's rows off their place during a glide (9 checks) and (2) the end fade above an inset after a scroll (2 checks), likely one cause in our ported fade patch;
  - (3) a window not zoomed by a double press on its bar, (4) a shell overlay not covering its button, (5) capture rectangles empty at scale 1 for some controls: a Wayland group, where upstream now has its own stack;
  - (6) one canvas entry of 193 changing between its first two frames.
  - Ruled: sort each into our port's fault, a changed assumption, or upstream's own regression before fixing, in that order; an upstream regression goes into the reading's tripwires as evidence. The pin on main does not move.
- 2026-12-21T12:35Z Measured on the remote machine (cold release build of the native module, arm64, 6 jobs, no compile cache), the port against today's pin:
  - build time 1:32 against 1:54 (19% less); peak memory of one compile 3.25 GB against 5.93 GB (45% less: upstream split its main crate); module 37.9 MB against 41.0 MB (7.7% smaller).
  - The four unused features off save about 6% of build time and nothing in size (the link already drops what kit never calls); they stay off. The three that ride along with features we use cost nothing measurable once linked.
  - First two failing groups sorted: the fade above an inset (and probably the sidebar's glide) is our port missing upstream's new scroll-only path of 2026-12-20, which recomputes the edge fade without our insets: our port's fault, fix on the port's fork branch, being proven.
- 2026-12-21T12:37Z Part 1 run 50794172791 (all jobs, on main's pin d4eb1a3f): everything passed but two checks that were new.
  - a11y.tree-unchanged had no stored tree yet. Its 43 lines were the same on arm64 and x86_64 and are now stored as kit/tests/data/a11y/basics.txt.
  - patches.layer-only got the right outcome (exit 69, kit's line) but the renderer printed its own reason first; the check now accepts that line.
  - Pushed ed0e5c41 with x86_64 and painter for the green run.
- 2026-12-21T12:42Z port handoff (12:45 UTC):
  - fork clone build/t042/port, branch patched-2026-12-21, clean tree, nothing in progress; tip b95b23e1 pushed. The T330 conflict is resolved and committed (db06518f, overlay appearance); fa381538 (blur trail) is 54ca36df. Not ported, as ruled: d4eb1a3f, 7a0aeb0b.
  - kit/t042-rebase tip f7d8618b pushed: pin b95b23e1, objc2-metal MTLAllocation (the macOS fix), web-browser, web-video, pdf-preview and jspi off, t042-port/features.sh (remove before landing). Workflow run 50801882037 is in progress on it, with [macos].
  - previous run 50794459437 (6d618798): Linux built; 714 pictures pass; it failed with lists.side.*, fade.inset.y900 and y1800, shape.scale-*.zoomed, shell.overlay, cap-centring @1 (select, radio, switch, large checkbox) and first-frame.entries (Desktop: menus and a taskbar); x86_64 the same.
  - sorted: fade.inset (and probably lists.side). Upstream's new pure-scroll path in its spatial tree (382ac6e9, 2026-12-20) recomputes the edge fade without our insets. Fix: fork b95b23e1. NOT yet proven: remote check 20261221-123539 was rerun as a run started by hand (fade and lists parts after npm ci), result pending; run 50801882037 will also tell.
  - not sorted: shape zoomed (double press does not resize to the output), shell.overlay (the app window sits 20 pt higher under sway), cap-centring @1 (capture rect outside the frame), first-frame. Suspects: upstream replaced winit with its own rune-window since our base (3ed4d2b4 decorations fallback, 5829e585 shared wl_seat).
  - measured: cold native module build on the remote, port 1:32, 3.25 GB peak, 37,881,080 B; main's pin 1:54, 5.93 GB, 41,031,112 B; the four features off change neither size nor peak, and save about 6% time.
  - next: read run 50801882037's fade and lists results; then the Wayland group on the remote (window geometry under sway at scale 1, shape part with the compositor); then first-frame.
- 2026-12-21T12:45Z port: fade.inset proven fixed by fork b95b23e1 (remote 20261221-123854-3f3e: y0, y900, y1800 pass; they failed at 7b25bdb0). Cause, sorted: our port missed upstream's new pure-scroll path (spatial tree, 382ac6e9). lists.side.* still fail there: a separate cause, next.
- 2026-12-21T13:04Z port: lists.side sorted and passing (remote 20261221-125722-b3a6, the whole lists part passes):
  - cause: upstream changed what the check rests on. The renderer now fills a list's overscan lazily (4c426d10, f901e6fb, 2026-12-20/21), so the frame at rest holds only the sidebar's first group (rows i0 to i15). The check read the second group's header gap as 0 (main: gap 28; port: gap 0). The rows themselves were in place.
  - fix: kit 5ad4e16e, lists.py reads the gap scrolled to where the groups meet when the first frame lacks the second group.
  - kit/t042-rebase tip: 4168cdda (adds t042-port/wl-probe.mjs, temporary). Next: the Wayland group.
- 2026-12-21T13:04Z The port's first two failing groups are sorted (the port agent):
  - The fade's inset: the port's own fault (upstream's new scroll-only path recomputed the fade without our insets); fixed on the fork's port branch, seen failing before and passing after.
  - The sidebar list's glide checks: upstream now fills a list's rows beyond the view on demand, so a resting frame held only the first group and the check misread a gap; the check was changed and the lists part passes.
  - Coordinator: a changed check is not accepted alone here. Rows built on demand is a change in behaviour, so a fast fling and a scroll-bar drag must show no frame with a missing row at the port's pin, and it goes into the reading of upstream's direction.
  - The macOS compile is green on the port. Next: the three Wayland failures.
- 2026-12-21T13:05Z Part 1 green: run 50802153071 on kit/t042-patch-checks (ed0e5c41), main's pin d4eb1a3f.
  - The arm64 jobs and the painter's job passed; x86_64 unit-pictures, conformance and behaviour-1 passed; the macOS compile passed in run 50794172791, with no Rust changed since.
  - The table in kit/patches/rune/README.md has no PENDING row.
  - Ready for the coordinator to land. The probe branches (kit/t042-probe-a to h) are deleted once it has landed.
- 2026-12-21T13:06Z Part 1 landed on main as 4d2b81f3 (branch head ed0e5c41, run 50802153071 green; read by the coordinator): the table of what proves each patch with no pending row, two new behaviour checks (a frame's presentation confirmed on the CPU painter; a layer surface or nothing), the assistive tree against a stored one, the single-context variant in the conformance defaults, the steps of a gated rebase, the reading of upstream's week with its tripwires, and a proposed patch for a dead Wayland display.
  - The seven probe branches (never merged, used to prove checks by taking a patch off) are left in place: an unmerged branch is not deleted without the owner's word.
- 2026-12-21T13:13Z port: the coordinator's rulings of the hour carried out.
  - The lift's carry is ported, as ruled once T331 was on main: fork d3c6b3cc (7a0aeb0b) and 43560130 (d4eb1a3f), pushed on patched-2026-12-21. Nothing else on patched is missing: 3c837460..patched is c1e61dbb, 7a0aeb0b, d4eb1a3f, fa381538 and b928a1ff, all ported now.
  - kit/t042-rebase merged main (a merge; Part 1 with it): 4f9c027e (patch-checks) and the merge of main after it. The port's pin, lock and caret text are kept; the behaviour shards take main's new parts (edge-fade, spelling, shell-appearance). The pin is 43560130 at 5786a02f, and the README's lift row names the two commits at the port.
  - Rows built on demand: new checks lists.side.fling, .bar-drag, lists.tmpl.fling and .bar-drag (lists.py, kit 7f86e5bc). All four pass at today's pin b928a1ff (remote 20261221-130703-d80a). The direction is in the reading doc (8b51a788), with 4c426d10 and f901e6fb.
  - Running at the port (remote 20261221-131321-7e7f): lists, mac-list conformance (scroll.edge.lifts), cap-centring, and a probe of the Wayland group (wl-debug.sh).
- 2026-12-21T13:26Z port: both remote slots are taken by other branches (t283-round3, t292-scale) since about 13:24, so I'm not queuing. A workflow run on the merged port (main, the lift's carry, the lists fix) with the painter's job instead, as the remote rule says.
- 2026-12-21T13:40Z port handoff (13:45):
  - Fork patched-2026-12-21: tip 43560130, pushed, clean. It now carries everything on patched (the lift's carry is d3c6b3cc and 43560130).
  - kit/t042-rebase: tip 132cbe1a, pushed, clean, no merge in progress. Main is merged (Part 1 with it); the pin is 43560130. Temporary files under kit/t042-port/ (use-fork.sh, features.sh, wl-probe.mjs, wl-debug.sh) go before landing.
  - No workflow run exists for 44ab7404: an empty commit touches no kit/ path, so nothing started. The last run is 50801882037 (f7d8618b). Remote 20261221-134010-2835 is a canvas-fit probe for cap-centring.
  - Groups:
  - fade.inset closed (fork b95b23e1).
  - lists.side sorted: the header gap is misread under lazy overscan. Fix 60ddf07d, not yet proven at the port.
  - shell.overlay sorted: the renderer now holds a window to its declared minimum of 420x400. Fix proposed, awaiting a ruling.
  - zoomed, cap-centring @1 and first-frame are open. First-frame looks like a following thread showing its end before the rows near it are measured.
  - Next: merge main's head (ce3bf4c9, 3b40a7a0); start a run with kit/tests/tools/ci painter for lists, zoomed and the merged checks; sort cap-centring from the probe.
- 2026-12-21T13:41Z Third failing group sorted (shell.overlay): upstream's new windowing code holds a window to the minimum size it declares (420 by 400, the renderer's default), where the old one opened a 400 by 300 window below it. Not fixed in the port or in the test: kit names a window's minimum itself (T350, the framework agent), landing on main on its own.
- 2026-12-21T13:42Z port: shell.overlay stays failing at the port, as ruled: kit will name a window's minimum itself (T350, branch kit/t350-min-size). The test app is not changed; I'll run T350's check at the port's pin when it exists. Reading doc line added (90e973f5). kit/t042-rebase tip 90e973f5 (main merged at 64e5aad4); painter run started on 64e5aad4.
- 2026-12-21T13:44Z Fourth failing group sorted (the centring of controls' captions at 1x): the canvas, when it fits its window to an entry's stage, was ignored by the old windowing code under the test compositor, so an entry wider than its stage was still whole; upstream's obeys, and the controls past 840 pt fell outside the window. Ruled: the entry declares the size it needs, every other entry wider than its stage is found and given its size in the same commit, and it lands on main on its own.
- 2026-12-21T14:14Z port handoff (14:15):
  - Fork tip 43560130. kit/t042-rebase tip: the probe commit after 9efcb232, pushed, clean; main merged at 64e5aad4.
  - kit/t042-stage-sizes 292c6792 (from main, one commit): the agent canvas fits content entries. Its workflow run is in flight. It closes cap-centring @1 (54 measured, 0 failures at both pins on the remote).
  - Run 50813559230 (64e5aad4, all jobs):
  - lists closed (60ddf07d).
  - shell.overlay waits for T350; at the port T350's check passes with its kit change and fails only 'small' without it.
  - zoomed: the remote probe 20261221-141330-2519 is in flight.
  - a11y.tree-unchanged is new: the frame gains Collection and loses read-only, because AccessKit was replaced by rune-a11y. The reference move is the coordinator's call.
  - first-frame: one entry.
  - Next: sort zoomed from the probe; first-frame; once stage-sizes and T350 land, merge main and run the gate with [x86_64] [macos] [painter].
- 2026-12-21T14:14Z The port's run 50813559230 (with main merged): lists green in full on both architectures. Failing: the two groups that wait on kit's own changes (the agent canvas's fit, T350), the zoomed shape check (open), one entry's first frame (open), and a new one: the accessibility tree's reference differs on the application's frame, because upstream has replaced AccessKit with its own accessibility layer.
  - Ruled by the coordinator: the reference moves on the port branch with the difference written in the reading. Before the pin can move, three answers with evidence: what the port gives VoiceOver on macOS (AccessKit gave us that), which accessibility checks ran green at the port, and a paragraph for the reading. The two held AccessKit patches are neither carried nor dropped blind: the check that proves them is run at the port without them.
- 2026-12-21T14:20Z Port (t042-port), 14:25: coordinator's rulings on #780 (a11y).
  - a11y.tree-unchanged: the reference moves on kit/t042-rebase only, in one commit with the diff judged line by line in the reading doc; main's is untouched.
  - macOS: upstream has its own NSAccessibility bridge (rune-a11y/src/macos, about 7,200 lines, since 2026-12-15, in place of accesskit_macos), turned on by kit's accessibility feature and compiled by the macOS job. It has not been run under VoiceOver.
  - AccessKit filter pair (d68e238b, bb1be371): dropped at the port. At the port, with no pair and no AccessKit, an assistive client adds at most 2.2 ms to a first visit (run 50813559230), against 3 to 9 ms with the pair at the old pin.
  - Linux: 39 a11y checks pass at the port on each architecture; only a11y.tree-unchanged fails. All but that one read the renderer's own tree through inspect, not AT-SPI.
  - Zoom: our compositor does not answer the double press with a maximized configure as far as one app's traffic shows. Remote probe 20261221-141811-d24e dumps every app's traffic and the full tree diff.
  - stage-sizes run 50815362341: canvas.switch failed (Panning, 6.33 frames against 6, runner speed 1.11). Sorted as not the change's: that check runs the interactive canvas, which the change leaves alone. The failed job was rerun once.
  - Tips: fork patched-2026-12-21 4356013040; kit/t042-rebase 9d17e825 (pushed); kit/t042-stage-sizes 292c6792 (pushed).
  - Next: the probe's tree diff, then the reference commit and the reading-doc paragraph; the zoom's sorting; then the gate run once stage-sizes and T350 are on main.
- 2026-12-21T14:20Z The port's accessibility, answered by the port agent: on macOS upstream has its own bridge to the system's accessibility (about 7,200 lines, added 2026-12-15 in place of AccessKit's); it compiles in our macOS job and has never been run under VoiceOver. So the gate gains a line: the port's canvas under VoiceOver on the macOS test VM, compared with the old pin on the same controls.
  - The two held AccessKit patches are dropped at the port by their own row's rule: with accessibility on, the port adds 1 to 2 ms to the three scroll benches where the old pin with the patches added 3 to 9.
- 2026-12-21T14:28Z Port (t042-port), 14:31.
  - Accessibility: the reference tree moved on the port (8aa55813), with each difference judged in the reading doc. The diff is five lines, none worse.
  - The tree check's state numbers are shifted by 32 because it parses gdbus's type word. The parse fix is the coordinator's call.
  - VoiceOver gate line and the AccessKit pair's drop are in the README (def2670d).
  - zoomed sorted as our check's race: the double press came while the stopped app's pong was still in flight, so the window was still marked not answering. Fix f9a7d48f (wait for answering).
  - main merged into the port (7bb91bc7).
  - In flight: remote 20261221-142812-c7e2 (shape with the fix; then first-frame on the failing entry, as pinned and with upstream's instant-pose cap lifted); stage-sizes rerun 50815362341 (conformance).
  - Tips: fork 4356013040; kit/t042-rebase b6cdebc2+1 (pushed); kit/t042-stage-sizes 292c6792.
  - Next: read the probe and sort first-frame; land stage-sizes on the rerun's verdict; merge main again, then the gate run with [x86_64] [macos] [painter].
- 2026-12-21T14:28Z From the port agent: the accessibility tree's difference at the port, read correctly (the check's parse shifted every state number by 32), is five lines, roles and names all the same: the frame is no longer focusable (same for a reader), the frame and a list gain the collection interface, two text fields gain the text interfaces (a reader gets the text and the caret), a row out of view is no longer marked showing. 39 other accessibility checks ran green at the port on both architectures, but they read the renderer's tree, not what a screen reader gets. The zoomed shape check was our check's race (a press sent before the app was seen answering again).
  - Ruled by the coordinator: a branch from main with the parse fix and the race fix; and, since one check over 43 objects is all that reads the Linux bridge, a second reference over a richer screen and three live cases (an action, a value, a focus move), captured at today's pin first and then judged at the port. The VoiceOver line runs both pins in one session on the macOS test VM.
- 2026-12-21T14:35Z The agent canvas's fit to content landed on main (branch kit/t042-stage-sizes at 292c6792, run 50815362341 green after one rerun of a timing check in the interactive canvas, which this change does not run; no picture changed). The count in the branch's own commit message (47) is the scan's over every kind of entry; the entries sized by their content that ran past the window were 30, as the landing's message says. The zoomed shape check's fix is proven at the port, twice at each scale.
