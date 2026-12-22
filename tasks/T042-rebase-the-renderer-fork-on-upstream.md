---
id: T042
title: Rebase the renderer fork on upstream (first weekly rebase)
status: done
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-22T03:20Z
---

## Goal

The owner (2026-12-16): "Let's make a note to rebase on upstream UI framework at least once a week so that we don't fall behind." (D67, refined.)

On that day the fork's 19 commits sat on an upstream commit of 2026-12-15 and upstream was 1066 commits past it.

The first rebase, following kit/patches/rune/README.md: a new dated branch of the fork with our patches on upstream's head, each patch fixed or dropped with a note, the pin moved, the full suites on Linux and the canvas on macOS.

It starts once the renderer changes in flight have landed (the sidebar batch, the glide, T040), so that nothing is rebased twice. The next one is due a week after this one lands.

## Choice

The renderer update is ready behind its gate (D215). Do we move our pin to it?

What it is: our patches ported onto the renderer's upstream head of 2026-12-21, one week and 2,563 commits after our base. In that week upstream replaced almost every outside library it stood on (windowing, GPU, text, layout, accessibility, image and font reading) with code of its own.

What the gate measured, the port against main's pin:

- Suites: all green on arm64, x86_64 and macOS, three full runs, the last on main as of this evening (run 50922943450, 18 jobs).
- Our own patches: 29 behaviors proven by revert; 25 pass by name, 2 are patches upstream made unnecessary, 2 are picture checks that pass.
- Pictures (962): 930 identical or within anti-aliasing noise; 32 real differences in 9 entries, each looked at. Hebrew is no longer drawn bold beside regular Latin. The animated number's difference was a fault of ours, fixed on main (T360); it is now identical in layout at both pins.
- Size: the native module is 7.7% smaller on arm64 (37.9 MB against 41.0), smaller on x86_64 and macOS too.
- Memory: the Tasks app at rest 169 MB against 177. First frame the same (about 50 ms).
- Build: the cold build's peak memory about halves (3.25 GB against 5.93 on the build machine), and it is faster.
- VoiceOver on the macOS test machine: every caption says at least what it says today; three are more exact. Over AT-SPI on Linux a screen reader gets more (text in fields, tables by row and column).
- The canvas on your Mac, off-screen: all 205 entries render at both pins.

The reading of upstream's direction (621 lines, kit/docs/renderer-upstream/2026-12-21.md on the branch kit/t042-rebase) concludes: follow with care.

- For: the interface we build on held through the whole rewrite (all 99 names we use), the structure is going where a system framework wants (smaller crates, features that cut subsystems), and the fixes for our own targets land there fast.
- Care: the foundations are a week old, written by agents at hundreds of commits a day, with no fuzzing, and the font, image and SVG readers take untrusted input. Upstream tests neither arm64 Linux nor a Wayland session: we are its Linux tester. Following now costs a port each time, not a rebase.
- A hard fork at our base would have to carry roughly 300 to 600 fixes a week by hand: work we do not have the hands for today.
- Of the five things that would reopen the fork question, none fired this week. One point is not checked: whether two of upstream's new crates (its spell checker and its font shaper) carry code ported from other projects without their notice. Checking means comparing with those projects' sources.

If you say yes: I merge main into the port once more, land it on a green run, move the pin, tell the base system's coordinator a day ahead for the image, and rebuild your canvas. The next move is in two to four weeks, as D215 says.

1. Yes, move the pin to the port
2. Yes, and first check the provenance of the two crates (about a day)
3. Hold: stay on today's pin and look again at the next reading
4. Stop following: bring me a plan for a hard fork

Lean: 1

## Answer

- 2026-12-22T00:13Z option 1: Yes, move the pin to the port

## Done when

- [x] A dated branch of the fork with our patches on upstream's head; patches upstream made unnecessary dropped, each with a note.
- [x] The pin moved; full suites pass on Linux; the canvas checked on the owner's Mac.
- [x] The patch notes' upstream base updated; the next weekly rebase created as a task.
- [x] Checked by the coordinator and on main.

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
- 2026-12-21T14:51Z Port (t042-port), 14:55.
  - kit/t042-check-fixes (from main): shape's zoom race fixed; the tree check's parse fixed, with the stored tree moved by the shift alone (a recording at today's pin left it unchanged); a new behaviour part 'assistive' (shard 2) with two richer AT-SPI trees and three live cases. All pass at today's pin, twice. Its workflow run is in flight on 68b5e3f3.
  - zoom fix proven at the port: both zoomed checks pass.
  - The fit against T350's minimum at today's pin: no content entry ends at the minimum, and timing is unchanged.
  - first-frame at the port: 4 of 4 fail, as pinned and with upstream's instant-pose cap lifted (that hypothesis is ruled out). Next ablation: the idle overscan gate off.
  - Tips: kit/t042-rebase 997b8820+2 (main and check-fixes merged); fork 4356013040.
  - Next: read the port probe (assistive diffs, basics, first-frame ablation); the check-fixes run; then the gate run.
- 2026-12-21T15:06Z Port (t042-port), 15:07.
  - Gate run 50829498376 started on kit/t042-rebase c0ceb996 with [x86_64] [macos] [painter]. It includes main and kit/t042-check-fixes.
  - The port's pin is now fork abdd0afa: the spell dictionaries' accepted_in, cherry-picked onto patched-2026-12-21 at the coordinator's word.
  - Accessibility at the port: the new trees differ only for the better (Collection, Table, Text and EditableText added). 29 out-of-view objects are no longer called showing, checked by their extents. The live cases pass at both pins.
  - first-frame (Desktop taskbar entry): still unsorted. Upstream's instant-pose cap and idle overscan gate are both ruled out by ablation, 4 of 4 failing each.
  - Next: read the gate run, sort its pictures, send the gate report.
- 2026-12-21T16:34Z The port agent's turn hung at 15:40Z on reading a picture and stayed so for 56 minutes; found by the coordinator's stalled-agent watch at 16:10Z (a message was queued, which could not reach a hung turn) and again at 16:34Z, then stopped and resumed by the coordinator at 16:36Z. Meanwhile the gate run 50829498376 on c0ceb996 ended with failures in behaviour and behaviour-2 on arm64 and conformance on both architectures; its reading is asked of the agent.
- 2026-12-21T16:35Z Port (t042-port), 16:45. Stalled 15:40 to 16:36 on reading a picture; resumed by the coordinator.
  - Gate run 50829498376 (c0ceb996) read. Two failing cases: first-frame on the Desktop taskbar entry, both architectures (known since run 50813559230), and window-motion.turn-back, arm64 only (new; its only failing term is one 268 ms gap between samples against 250).
  - Groups closed by this run: shell.overlay, zoomed, cap-centring, a11y.tree-unchanged and the assistive part all pass on both architectures.
  - kit/t042-check-fixes x86_64 run 50833127130 on 68b5e3f3: green on both architectures.
  - Pictures, arm64, main 50823728912 against the port: 352 identical, 598 within 2 levels, 4 within 32, 28 above. Their sorting is in progress.
  - Fork patched-2026-12-21 at 9f58fe70 (corrector 6e15acfd ported); 4aa22e07 to follow. Repin commit 263c6d22 held locally until the next push.
- 2026-12-21T16:36Z The checks landed on main as a21162a0 (branch kit/t042-check-fixes at 68b5e3f3, run 50833127130 green on arm64 and x86_64, the stored assistive trees holding on both): the assistive part over AT-SPI on controls and tables, the tree check's state words, the shape check's zoom. The two lists of behaviour parts were merged by hand with main's focus-at-start part; the partition check passes (37 parts in 2 shards).
  - Gate run 50829498376 on c0ceb996, the agent's reading: conformance on both architectures fails one case, the first frame of the desktop entry with a Messages thread, where the scroll to the thread's end is applied one frame late at the port (a difference of the port, 8 of 8 before; not the font cause); behaviour-2 on arm64 fails one timing term of window-motion (a 268 ms gap between samples against 250, every motion term passing); nothing else. Next gate push after main is merged and the two spelling patches are on the dated branch.
- 2026-12-21T16:36Z Port (t042-port), 16:55.
  - Fork patched-2026-12-21 now at 525c3242, with the three spelling patches from patched (abdd0afa, 9f58fe70, 525c3242), each applied clean.
  - kit/t042-rebase 865a3510: main merged (focus-at-start; focus_when_shown is unchanged at the port); the shards keep both new parts; the reading notes upstream's draw-now fonts (T356).
  - A second gate run was started with [x86_64] [macos] [painter]: the first compile of the corrector at the port.
  - Now: the first-frame failure, read as the Messages thread's Show End applied one frame late (frame 1 shows the thread at its top). Then the picture sorting.
- 2026-12-21T16:39Z Port (t042-port), 17:15.
  - main merged again (kit/t042-check-fixes landed, 37 parts), the port's trees kept; gate run on d1bc0a51 in flight.
  - first-frame is now a gate item (coordinator). A trace probe of the Messages thread's scroll to its end is pushed (ff-trace.sh). It waits on the remote: both slots have been busy since 16:27, with other branches' jobs.
  - Pictures, arm64, main against the port: 352 identical, 598 within 2 levels (noise), 32 real. Looked at:
  - Hebrew text is now drawn at the Latin text's regular weight (main drew it bold): upstream's improvement. This covers fade-truncation and text-area selection.
  - A truncated label keeps one more letter (row-and-column): upstream's text measure.
  - The animated number's steady-width column sits 5 to 9 pt closer at scale 1: a real change whose cause has not been read.
- 2026-12-21T16:50Z Port (t042-port), 17:40. First trace of the Messages thread (remote 20261221-164601-a91f): at the port the Show End request arrives in the same frame and finds the thread already at its end (offset 412 = max 412).
  - The bad first frame is still about 120 pt short of the true end. So the extent is an underestimate in frame 1 (the template list's rows not yet measured), and the end moves in frame 2.
  - A second trace, of the virtual list's passes in scroll_to_bottom and of the keep-end moves, is running.
- 2026-12-21T17:08Z Port (t042-port), 18:15.
  - Gate run 2 (50847982062 on d1bc0a51): every build is green (arm64, x86_64, macOS), so the corrector compiles at the port.
  - window-motion.turn-back passed this time, so it was a sampling stall.
  - Still failing: first-frame on the taskbar entry (both architectures), and inline-text's 60 s limit on arm64 unit-pictures.
  - Second trace (remote 20261221-165253-056c): the commit lays the thread out at its true extent (412). The scroll-to-end's virtual pass then remounts it as a fresh bottom-pinned window (upstream's PinnedFirst budget): extent 236, then the rows above are filled in over the next frames (236 to 412, upstream's PinnedFill), with keep-end following.
  - Probe running: a following template list mounted in one pass (VirtualFill::Eager, a backend-only change).
  - Fork: the port branch is at ceb4dedd, with the fallback-fonts patch ported from T356's file; the kit pin follows (81f318e3).
- 2026-12-21T17:09Z Gate run 2 (50847982062 on d1bc0a51): builds green on arm64, x86_64 and macOS with the spelling corrector at the port; window-motion's timing term passed (a sampler stall the first time). Failing: the first frame of the desktop entry with a Messages thread, on both architectures, and one inline-text 60 s case on arm64 (Node's lock-up after exit, T356).
  - The first-frame difference traced by the agent: at the port the scroll to the thread's end remounts the list under upstream's budget for a pinned list (visible rows plus a guard), and upstream then fills the rows above over about eight frames; so the first frame is not the settled one. It is upstream's budgeted fill meeting D70, not a patch of ours. The agent is trying the renderer's own eager fill for a list that follows its end, from the backend, with no fork change.
- 2026-12-21T17:19Z Port (t042-port), 18:30.
  - The eager probe failed 4 of 4 (remote 20261221-171031-8a22): VirtualFill::Eager on a following list does not fix the desktop's first frame. So the budgeted fill is not the cause, and that change is dropped.
  - The extent's growth after frame 1 (236 to 412 over about 8 frames, in uneven steps) looks like an eased change.
  - A trace with a backtrace at the growth is running (remote 20261221-171903-eede).
  - For the coordinator's cost question: a 10,000-message thread probe (longthread) is on the port and on kit/t042-check-fixes (main's pin, as a probe vehicle). It is not run, since Eager is dropped.
- 2026-12-21T17:25Z Port (t042-port), 18:40. Backtrace (remote 20261221-171903-eede): after frame 1 the thread's extent grows from step_motion, through step_scroll_by.
  - So rows are animating their layout after the scroll-to-end's virtual pass remounts them; it is not a measurement.
  - That pass commits with the default (animated) Tx.
  - Probe running (remote 20261221-172546-a8ed): the passes committed with Commit::Instant, a candidate fork patch.
- 2026-12-21T17:32Z Port (t042-port), 18:55. first-frame found and fixed.
  - Cause: Tx::scroll_to_bottom_instant's virtual passes committed with the default (animated) transaction. At upstream's head the rows remounted around the end then move to their places over the next frames (traced to step_motion), so the first frame is short of the end.
  - Fix: a new fork commit, 8f5f1541 on patched-2026-12-21. When every request is instant, the passes commit with Commit::Instant; a glide is unchanged.
  - Proof: first-frame passed 4 of 4 with it (remote 20261221-172546-a8ed), against 4 of 4 failing without.
  - Not a fix: Eager fill, ruled out by a probe.
  - Recorded in the README table and in the reading doc (a second place where upstream settles over several frames).
  - kit/t042-port/ removed; main merged.
  - Gate run 3 started on 303d7e7a with [x86_64] [macos] [painter].
- 2026-12-21T17:32Z The first-frame difference at the port, found and fixed by the agent: the scroll to a list's end commits its passes with the default transaction, which animates at upstream's head, so the rows remounted around the end glide to their places over about eight frames. Fix on the dated branch (8f5f1541, ten lines): when every request in the batch is instant, the passes commit instantly; a glide to the end is unchanged. The check on the desktop entries passed 4 of 4 with it, against every run failing without it; eager fill had been tried first and failed 4 of 4.
  - Gate run 3 on 303d7e7a, with main merged, on arm64, x86_64, macOS and the compositor job.
- 2026-12-21T17:33Z Port (t042-port), 19:10.
  - A measurement on the remote is running at both pins: the port on kit/t042-rebase, and main's pin through kit/t042-check-fixes (main plus a probe file, used only as a vehicle).
  - It measures the module size, the Tasks app's bundle, the first frame's time and CPU, and memory at rest for the Tasks app and the canvas, three starts each.
  - Gate run 3 is in flight.
- 2026-12-21T22:31Z Port (t042-port), 22:35. Resumed after a usage stop at about 17:47.
  - Gate run 3 (50858930926 on 303d7e7a: main merged, probes removed, pin 8f5f1541, [x86_64] [macos] [painter]) PASSED: every job green on arm64, x86_64 and macOS.
  - Measured on the remote, the port against main's pin:
  - Tasks app at rest: 169 MB against 177 MB.
  - Tasks first frame: about 50 ms after launch at both pins.
  - Canvas at rest: a median of 1,223 MB against 1,360 MB (noisy, ±120 MB).
  - Canvas first frame: about 2.9 s warm at both pins.
  - Now: run 3's pictures against main's, and the gate report.
- 2026-12-21T22:34Z Port (t042-port), 22:50. Gate run 3 read and sorted.
  - 50858930926 on 303d7e7a: green on arm64, x86_64 and macOS, with the painter's job.
  - Module size: arm64 37.88 MB (main 41.03), x86_64 43.11 MB (main 46.46), macOS 33.95 MB (main 34.93).
  - Revert-proven checks: 29 rows; none failed; 25 had their checks found by name, passing. Of the other four, two are dropped patches and two are picture checks inside the green unit-pictures job.
  - Pictures (arm64, against main's run 50823728912): 332 identical, 596 within 2 levels, 2 within 8, 32 real.
  - The gate report goes to the coordinator now.
- 2026-12-21T22:35Z Port (t042-port), 23:00. Gate report sent to the coordinator and to the T042 agent.
  - Three of its claims were withdrawn in a follow-up because I could not back them: what each turned-off feature saves, the cause of the inline-runs change, and the exact label text.
  - One finding is open for the coordinator: the animated-number column at scale 1.
- 2026-12-21T22:35Z Gate report from the port agent, read by the coordinator (run verified: 50858930926 on 303d7e7a, 16 jobs, all green on arm64, x86_64 and macOS with the compositor job).
  - Against main's pin:
  - Native module: arm64 37.9 MB against 41.0 (7.7% smaller), x86_64 43.1 against 46.5, macOS 33.9 against 34.9.
  - Tasks app at rest 169 to 170 MB against 175 to 178; its first frame 46 to 51 ms warm against 47 to 49 (77 ms on the cold first start). Canvas at rest and first frame: no worse, noisy.
  - A cold build of the module on the workflow: 4m43s at 3.15 GB; on the remote machine 1m32s at 3.25 GB against 1m54s at 5.93 GB at main's pin.
  - Pictures (962 on arm64): 332 identical, 598 within anti-aliasing noise, 32 real differences in 9 entries.
  - Pictures looked at by the coordinator from crops: Hebrew text is drawn at regular weight at the port where main draws it bold beside regular Latin (an improvement); the animated number entries have the steady-width column 5 to 9 pt closer to the plain one, and the whole row a few points left: not explained yet, and it is a component designed with the owner, so its cause is found before any reference moves.
  - The 29 proven-by-revert rows: 25 pass by name, 2 are dropped patches, 2 are picture checks inside the green pictures job.
  - Remaining before the gate is put to the owner: the cause of the animated number difference; main merged; VoiceOver on the macOS test machine at both pins; the coordinator's own start on the Mac.
- 2026-12-21T22:41Z Port (t042-port), 23:05. The animated number's narrower box is explained and proven.
  - Cause: AnimatedNumber always renders an empty prefix and an empty suffix text element (number-cells.ts).
  - The old renderer laid out an empty text element one space wide: 5.0 pt at 18 pt, so about 10 pt per number with neither prefix nor suffix.
  - Upstream's head lays it out at zero width.
  - Proven on the remote with a probe app at both pins: an empty text element is 5.0 pt wide at main and 0.0 at the port. Plain text '1,204' is 45.7 pt at both, and the port's AnimatedNumber is 45.7, the same as the text.
  - Merged main (eb7e7904, three behaviour shards) into kit/t042-rebase as 791de493 and pushed with x86_64, macos and painter asked for.
- 2026-12-21T22:42Z The animated number difference, explained by the port agent and proven with a probe at both pins: the component always emits a prefix and a suffix cell, an empty text element is one space wide at main's pin (5.0 pt at 18 pt) and has no width at upstream's head. So main's number carries 5 pt of blank on each side: 1,204 at 18 pt is 55.6 wide at main and 45.7 at the port, which is the plain text's width exactly. A value change behaves the same at both pins. The port is right by the font's metrics. Fixed on main on its own as a new task, so the look changes where the owner sees it; then the port shows no difference for these entries.
  - One part not explained: with steady width the port is 0.3 pt wider than main after the 10 pt is taken off (a guess of the agent's, not proven: the tabular comma).
- 2026-12-21T22:56Z Port (t042-port): run 50916046953 on 791de493 (main merged, three shards) PASSED. Every job is green on arm64, x86_64 and macOS, painter included.
- 2026-12-21T22:56Z The port's run on the merged tree (791de493, main with the three shards): 50916046953, 18 jobs, all green, verified by the coordinator. The VoiceOver comparison at both pins is given to the port agent to run on the macOS test machine; the coordinator is building the port's Mac module for an off-screen look at the canvas at the new pin.
- 2026-12-21T22:57Z Port (t042-port), 23:00. Starting the VoiceOver check on the macOS test VM, at both pins, as the coordinator asked.
  - The animated number's empty cells are being fixed on main as T360.
- 2026-12-21T23:01Z Port (t042-port), 23:10. Setting up the VoiceOver check on the macOS test VM.
  - The VM is unlocked, and VoiceOver is off.
  - The accessibility and screen-capture permissions are already granted to the tools from the earlier spike; nothing new was asked for.
  - Two checkouts: main at 9c9e3d48 (pin 922c13dc, the old pin) and kit/t042-rebase (the new pin).
  - Building each native module and the demo's bundle, niced, one at a time; the old one is building now.
  - Driver: vmt from the macOS VM test spike's sources, plus one command to find VoiceOver's caption window.
- 2026-12-21T23:09Z The coordinator's own look at the port on the owner's Mac, off-screen (the port's Mac module built in 144 s at 3.0 GB peak): 88 component entries and 117 prototype entries render at both pins with none failing; 87 ms an entry against 76 at main for the components, 308 against 334 for the prototypes.
  - Component pictures, pixel by pixel, 176: 106 identical, 59 within 8 levels, 11 beyond. Of those: the animated number's four (explained, T360); inline runs (fallback glyph edges); the submenu's shortcut glyphs (20 pixels, not visible at view size).
  - One real difference that the workflow cannot see, because macOS only compiles there: in the entry "Text fields: spelling" on macOS, the misspelled words are marked at main (mispelled, teh) and not marked at the port, in the off-screen render. Either the marks arrive later at the port than the render waits, or spelling marks are lost on macOS at the port. Given to the port agent to settle in a real window on the macOS test machine.
- 2026-12-21T23:11Z Prototype pictures on the Mac, pixel by pixel, 234: 44 identical, 167 within 8 levels, 23 beyond, looked at by the coordinator from crops. The Messages search entry sits about one pixel higher in its thread at the port (same rows and text); the now-playing entries differ in a blur cross-fade caught at a slightly different moment (a picture of motion, not a difference of the port); the rest are a few pixels at one edge of the compare frames. Nothing there for the gate.
- 2026-12-21T23:13Z T360 landed on main (a626c3c8): the animated number is as wide as its text on main now, so its entries should show no difference at the port after main is merged. Other empty text elements in the components, from the framework agent's reading: a Select's label with nothing chosen (its trigger is 0.28 em wider at main when it has no set width) and a table cell with no value (matters only for a column sized by its content). Both get narrower at the port; neither showed in the picture comparison.
- 2026-12-21T23:14Z Port (t042-port), 23:20. The VoiceOver check is running on the macOS test VM.
  - VoiceOver is on, and the caption panel is captured after each step.
  - Sequences: on basics, the whole screen walked, then the + button, the count and the Name field; on tasks, a walk, a task's checkbox activated through VoiceOver, and the new-task field; on the 10,000-row list, the first 20 rows, then rows 40 and 60.
  - The old pin's three screens are done; the new pin's are running.
  - Merged main (a626c3c8, T360; T356's backend line) into kit/t042-rebase as 669deb60.
  - The port keeps its own pin, 8f5f1541, which carries 922c13dc as ceb4dedd.
  - Pushed with x86_64, macos and painter asked for.
- 2026-12-21T23:30Z Port (t042-port), 23:35. VoiceOver check on the macOS test VM, kit's demo, at both pins: nothing is less at the new pin.
  - Basics, tasks and the 10,000-row list: every caption is identical, except three where the new pin is more exact.
  - Typing into an empty field no longer says 'selection replaced'.
  - Extending a selection by a letter says 'h, selected'.
  - A task's checkbox now toggles through VoiceOver at both pins (it did not on 2026-12-15).
  - The AX trees are identical but for one field's selected range, which the new pin reports.
  - Spelling on macOS at the port: marks are drawn on the VM in a real window, in the offscreen host and in kit-canvas snapshot (13 runs), identical to the old pin. The loss seen on the owner's Mac is not reproduced.
  - Candidate causes: upstream's new main-thread guard on the system spell checker, or a reply later than the picture.
  - Right-click suggestions: none at either pin, as the entry's note says.
  - VoiceOver was turned off afterwards and the session ended.
- 2026-12-21T23:32Z Gate, the two macOS items (the port agent on the macOS test VM, then the coordinator on the owner's Mac):
  - VoiceOver, the demo's three screens walked at both pins in one session, captions compared one by one: every caption at the port says at least what main's pin says. Three differ, each more exact at the port (typing into an empty field no longer announces a replaced selection; extending a selection speaks the selected letter). The accessibility trees read from another process are identical in role, id, title, value and frame (49, 50 and 128 elements), but for one field that now reports its selected range. Not covered: a slider, and the canvas's components.
  - Spelling marks: not lost. On the test VM both pins mark both words in a real window, in the off-screen host and in the canvas's snapshot, alone and in the whole folder. On the owner's Mac the coordinator ran the entry's snapshot three times at the port (669deb60's module) and once at main: marks in all, and the four pictures identical in pixels. So the port's missing marks in the coordinator's first whole-folder run were timing: the system's spell service answers after the picture when it is cold, and a snapshot's idle does not wait for that answer. That holds at main's pin too; it is a property of the picture tool, noted for the picture comparison, not a fault of the port.
  - A right-click on a marked word offers no suggestions at either pin, as the entry's note says.
- 2026-12-21T23:34Z Port branch 669deb60 (main with T360 merged): run 50922943450 passed, all 18 jobs, x86_64, macOS and the painter's job included.
  - The test VM's folder of this work is deleted (20 GB), at the coordinator's request.
  - The animated-number pictures wait for main's first finished run with T360 (50924181045).
- 2026-12-22T00:00Z Animated number after T360: port 669deb60 against main 8d27c111, arm64 pictures of the three entries (12 pictures).
  - Trees identical byte for byte: every box has the same place and size at both pins.
  - Pixels differ only by anti-aliasing, at most 2 of 255, the same noise as unchanged controls show between the pins.
  - So the extra space is gone at both pins and the entries agree in substance.
- 2026-12-22T00:03Z asked: The renderer update is ready behind its gate (D215). Do we move our pin to it? What it is: our patches ported onto the renderer's upstream head of 2026-12-21, one week and 2,563 commits after our base. In that week upstream replaced almost every outside library it stood on (windowing, GPU, text, layout, accessibility, image and font reading) with code of its own. What the gate measured, the port against main's pin: - Suites: all green on arm64, x86_64 and macOS, three full runs, the last on main as of this evening (run 50922943450, 18 jobs). - Our own patches: 29 behaviors proven by revert; 25 pass by name, 2 are patches upstream made unnecessary, 2 are picture checks that pass. - Pictures (962): 930 identical or within anti-aliasing noise; 32 real differences in 9 entries, each looked at. Hebrew is no longer drawn bold beside regular Latin. The animated number's difference was a fault of ours, fixed on main (T360); it is now identical in layout at both pins. - Size: the native module is 7.7% smaller on arm64 (37.9 MB against 41.0), smaller on x86_64 and macOS too. - Memory: the Tasks app at rest 169 MB against 177. First frame the same (about 50 ms). - Build: the cold build's peak memory about halves (3.25 GB against 5.93 on the build machine), and it is faster. - VoiceOver on the macOS test machine: every caption says at least what it says today; three are more exact. Over AT-SPI on Linux a screen reader gets more (text in fields, tables by row and column). - The canvas on your Mac, off-screen: all 205 entries render at both pins. The reading of upstream's direction (621 lines, kit/docs/renderer-upstream/2026-12-21.md on the branch kit/t042-rebase) concludes: follow with care. - For: the interface we build on held through the whole rewrite (all 99 names we use), the structure is going where a system framework wants (smaller crates, features that cut subsystems), and the fixes for our own targets land there fast. - Care: the foundations are a week old, written by agents at hundreds of commits a day, with no fuzzing, and the font, image and SVG readers take untrusted input. Upstream tests neither arm64 Linux nor a Wayland session: we are its Linux tester. Following now costs a port each time, not a rebase. - A hard fork at our base would have to carry roughly 300 to 600 fixes a week by hand: work we do not have the hands for today. - Of the five things that would reopen the fork question, none fired this week. One point is not checked: whether two of upstream's new crates (its spell checker and its font shaper) carry code ported from other projects without their notice. Checking means comparing with those projects' sources. If you say yes: I merge main into the port once more, land it on a green run, move the pin, tell the base system's coordinator a day ahead for the image, and rebuild your canvas. The next move is in two to four weeks, as D215 says. (1: Yes, move the pin to the port; 2: Yes, and first check the provenance of the two crates (about a day); 3: Hold: stay on today's pin and look again at the next reading; 4: Stop following: bring me a plan for a hard fork)
- 2026-12-22T00:03Z The gate's evidence is complete (the last item: the animated number's pictures against main's run 50924181045, identical in layout). The result and the reading are put to the owner as this task's question, as asked ('You can bring the results in a blocked task so that it's in my inbox.'). Nothing of the port reaches main until the answer.
- 2026-12-22T00:13Z answered: option 1 (Yes, move the pin to the port)
- 2026-12-22T00:14Z The owner's answer, 2026-12-22 00:13Z: option 1, 'Yes, move the pin to the port'. This is the first move under D215's gate.
  - The order, set by the coordinator so that the image the owner is playing with is not held up: the two fixes that image waits on (first windows placed again when a late panel arrives; the finger scroll's factor of 12 at today's pin) land first and the image takes the main commit just before the port; then the port lands, and the image moves to it as its own step with the OS coordinator.
  - Meanwhile the port agent merges main, makes the finger scroll fix at the port as well, and runs the full suites again on both architectures and macOS.
- 2026-12-22T00:18Z Owner's gate answered: the pin moves to the port. Work on the coordinator's five items (#1069):
  - main 93092952 merged into kit/t042-rebase (be06b05d), no conflicts.
  - T369's finger-scroll fix ported: fork 1ae1efae on patched-2026-12-21, the factor set to 1 in rune-window's Wayland seat and in the layer-shell machine.
  - T369's branch (check scroll-points) merged into kit/t042-rebase; the pin moved to 1ae1efae: c162f9a4, full run with x86_64, macOS and painter asked.
  - A probe without the fix (kit/t042-check-fixes 48a8d8e8) runs to see scroll-points fail at the port.
- 2026-12-22T00:22Z How the fork's patched branch moves, ruled by the coordinator on the port agent's two options: patched takes the port's tree by a merge that keeps the port's tree exactly (first parent the port, second the old line), pushed as a fast-forward, no force; the pin stays the port's commit and gets its pin- tag; the old line stays reachable by its tags. The next rebase starts from patched's first parent. The coordinator makes both pushes at the landing.
- 2026-12-22T00:24Z Port branch after the gate: 47e99a4c, run 50934254766 asking for x86_64, macOS and painter.
  - Found while reading the port's module: it linked libwayland-client (main's links only libc, libm, libgcc_s). On main the renderer's winit had turned on wayland-backend's dlopen for kit's own Wayland client; upstream's own Wayland code does not. Fixed in kit-backend-rune (wayland-backend's dlopen feature).
  - The fork's patched follows the move by a merge that keeps the port's tree (the coordinator chose this); README steps 1 and 8 written, tried in a local clone (the diff against 1ae1efae is empty, the push is a fast-forward), eb4c0646.
  - The probe run without the scroll fix was cancelled (the organization was at its job limit): the README row says the factor of 12 was read in both places at the port, and T369 saw its check fail at the old pin.
  - The waits here are on runners: 34 jobs were queued at 00:22.
- 2026-12-22T00:53Z Run 50934254766 on 47e99a4c failed.
  - Cargo.lock: wayland-sys takes once_cell with dlopen. Fixed in 067d7899, not pushed yet.
  - Conformance on both architectures: scroll-bar.shrinks-past-an-end.bar-long and bounce.always(.lists). Their two-finger drags of 80 points were 960 with the factor of 12; at one for one the stretch stays under their thresholds. These are T369's checks to adjust (main fails the same way with the old-pin fix). Asked the coordinator and T369's agent.
  - Everything else passed, scroll-points included, on both architectures, macOS and the compositor job.
  - The module links only libc, libm and libgcc_s again (read from the run's arm64 module).
  - Item 5 sent to the base system's coordinator: crates 482 to 280 in the lock, 293 to 115 compiled; spellbook (MPL) gone, the renderer's own MIT engine; run-time libraries, what each one's absence does and the check that covers it.
- 2026-12-22T00:54Z From the port agent's notes for the image's element: at the port an app's GPU path on Linux is Vulkan only (the EGL libraries are no longer loaded); without a Vulkan loader and driver a window stays on the CPU painter, quietly. Argued from the code, not observed, and no check of ours exercises it (the suites paint on the CPU).
  - The coordinator's gate for the image's move, added: a reading on the image that a window with the GPU allowed was drawn by the GPU, in the GPU virtual machine, before the element moves; and the Mac variant's answer on whether its graphics stack gives apps a Vulkan driver. Asked of both coordinators.
  - Also noted for the owner at the landing: the spelling engine at the port is the renderer's own (MIT), no longer the MPL-2.0 crate of D211; upstream describes it as an engine of its own design that matches the other's behaviour in places.
- 2026-12-22T00:54Z The Mac hardware coordinator answered the Vulkan question: yes, its variant's image carries the Vulkan loader, a hardware driver and the software one, and it was tried on the laptop. So no hold for that variant; the gate that remains for the image's move is the reading that the GPU drew a window, in the image's graphics run.
- 2026-12-22T00:55Z OS coordinator: for the image's step. The port agent's answers on the image's risks: ICU is looked up as libicuuc.so.85 down to .58 with versioned symbols (the image has .78: in range); a failed GPU hand-over prints a line and a diagnostic, and the positive reading (the adapter's name and the shader of the first GPU frame) exists in the renderer but is not exposed by the framework yet; under a software Vulkan driver the window stays on the CPU painter at idle by design, so the check must turn CPU-first off. Read on the lab PC's image (x86_64): every library loaded by name is present, with ICD files for lavapipe, virtio, Intel, Radeon, nouveau and Nvidia
- 2026-12-22T01:05Z Two checks added for the image's graphics run, both passing on the remote machine (arm64, lavapipe):
  - drawn-on: the inspect's window report says what draws the window (gpu, gpu-software, cpu, pending; the adapter; why the GPU was given up), and the log says it on each change. With the GPU asked for it read gpu-software on llvmpipe; on the software painter it read cpu.
  - word-breaks: a double-click on a Japanese word replaces the whole word found by ICU (東京), not one ideograph.
  - The renderer tries libicuuc .85 down to .58 with versioned symbols, so the image's ICU 78 is found; no patch needed.
- 2026-12-22T01:05Z On the port's branch (0731e2e8), while it waits for the scroll branch: a real reading of what draws a window (the inspect's window report says gpu, a software GPU, or cpu, with the adapter's name and the reason when the GPU was given up, and one log line when it changes), with a behaviour check that read a software GPU under the workflow container's own Vulkan driver on the build machine; and a check that a double-click selects a whole Japanese word, which passed there. The system's ICU version on the image is inside what the renderer tries, so no patch.
- 2026-12-22T01:12Z T369's finger checks merged (e15381ce, every swipe distance multiplied by 12, no threshold moved). Head 84cb2b66; run 50938291659 started.
- 2026-12-22T01:12Z Correction: the head is 89af0985 and the run is 50942158369 (the ids in the entry before were wrong).
- 2026-12-22T01:17Z Merged kit/t369-scroll-distance debf9f44 (which brings main 3716956c, localization included) into kit/t042-rebase: c461c8f7, pushed [skip ci] for the remote checks.
  - Conflicts only in the parts list and shard 3: both kept (scroll-points, template, drawn-on, word-breaks).
  - kit/Cargo.toml and Cargo.lock unchanged by the merge: the port's pin stays.
  - Remote run 20261222-011708-3c69: build, typecheck and npm test (the localization package's tests included) at the port.
- 2026-12-22T01:20Z Remote run 20261222-011708-3c69 at c461c8f7 passed: build, tsc, npm test (localization 45/45), Cargo.lock unchanged.
  - Workflow run 50943624123 started by dispatch on c461c8f7 with x86_64, macOS and the painter's job, at the coordinator's word; it replaces 50942158369.
- 2026-12-22T01:40Z Run 50943624123 (c461c8f7) failed in two places, everything else green (build, macOS, compositor, conformance, unit-pictures, behaviour-2, both architectures):
  - tasks.title-bar-window-reported compares the whole window report and does not know the new drawnOn field. Fixed in 866ebeeb: that check leaves drawnOn to its own part.
  - drawn-on.gpu: no first frame within 20 s on the GPU forced onto lavapipe, on both architectures; the log said gpu-software. On the remote machine it came at once. 866ebeeb waits up to 90 s and measures the time; remote run 20261222-014017-8943 tries it on four processors.
- 2026-12-22T01:42Z drawn-on.gpu, first frame with the GPU forced onto lavapipe (the coordinator asked for the number):
  - Workflow run 50943624123: more than 20 s on both architectures (the part's start and its traceback are 20.1 s apart); nothing in the app's log but the drawn-on line.
  - Remote machine, same container: 1.0 s on 18 processors with 1.1 s of processor time; 0.9 s on four (taskset) with 1.0 s, then 0.1 s with Mesa's cache warm.
  - So the processor count does not explain the runners' 20 s. e8aeb576 prints the app's processor time second by second beside the wait; run 50947067333 (dispatch, x86_64 + macOS + painter, on e8aeb576) will say whether it is work or a wait.
- 2026-12-22T02:06Z Run 50947067333 (e8aeb576): everything green but drawn-on.gpu on both architectures, which this time waited the whole 90 s with no first frame. So on the runners it is not slow work: the GPU-first window never presents there, while on the remote machine it presents in about 1 s.
  - The processor reading was only printed on success, so that run gave no profile. 46c56cea prints it on failure, with each thread's state and wait channel and the compositor's windows.
  - Merged origin/main (80e6e928, the scroll fix as landed) into the branch: ea1352d5. Conflicts kept the port's pin and lock, main's compositor check, and the port's README rows.
  - Remote run 20261222-020623-4f9a runs shard 3's parts in order up to drawn-on, on four processors, to find whether a part before it causes this.
- 2026-12-22T02:06Z The port's second full run (50947067333) is green on everything but the new check that a window was drawn by the GPU, on both architectures: with the GPU forced on (software Vulkan), the window never presents a first frame on the workflow's runners, in 90 seconds; on the remote build machine, in the same container, it presents in one second. So it is a wait, not slow work. The coordinator's ruling: this is the port's first question and can stop the landing. What decides it is whether an app can reach that state by itself (default settings, a window handed over to the GPU while animating under a software adapter); if it can, the port does not land until such a window falls back instead of hanging.
- 2026-12-22T02:09Z From the port agent, 02:09Z, read from the renderer's source: with default settings under a software adapter a window stays on the CPU at idle and moves to the software GPU only for a need the CPU path cannot draw (a list of eight kinds of drawing: among them element shaders, layer masks, effects, native surfaces); blurs and shadows stay on the CPU, degraded. And: our test app's default painter is the CPU one, so almost none of our checks runs the GPU path at all. A diagnostics run on the workflow's arm64 runner is started (the environment, each thread's wait, the last protocol messages).
  - The coordinator's note: whatever the cause, a suite in which nothing draws on the GPU path cannot vouch for the path every app uses on real hardware. A check that draws a set of entries on the GPU path (software Vulkan) and compares them with the CPU pictures is owed with this update, not after it.
- 2026-12-22T02:16Z Remote run 20261222-020623-4f9a replayed shard 3's parts in order up to drawn-on, on four processors: drawn-on.gpu passed, first frame in 0.1 s. So the hang does not come from an earlier part; it is something of the runners'.
  - One timing failure there, animated-number.exit-visible.first-render (drawn 95 ms against the rule), on a machine loaded by taskset; not seen in the workflow.
  - Diagnostics run 50951152774 (arm64, 0d433326) is reading the runner's environment, threads and protocol trace.
- 2026-12-22T02:29Z drawn-on's hang on the runners was the check's own fault, not the renderer's.
  - Runner evidence (diagnostics run 50951152774): the CPU case had no first frame in 90 s either; processor time flat; every thread asleep; the protocol trace shows the GPU window presented.
  - drawn_on used the demo's bundle, which shard 3 never builds; the remote machine had a stale copy. A missing bundle opens a blank window that never renders and never exits, with no error (seen on the remote): a kit finding to report.
  - Fix c56ad4fc: the components' test app. Remote: gpu 0.9 s, cpu 0.1 s, pass. Full run 50954380806 started (x86_64, macOS, painter).
- 2026-12-22T02:30Z The hang is explained, and it was not the renderer (the port agent, 02:29Z): the new check started the test app on a bundle that its job does not build. On the runner the window opened and stayed blank, every thread asleep, with no error; on the build machine an old copy of that bundle happened to exist, so it passed there. Proof: the same start on a path that does not exist gives the same blank window on the build machine. The check now starts the test app its job builds (GPU first frame 0.9 s, CPU 0.1 s on the build machine); a full run is started.
  - The blank window on a missing bundle is its own task, T384.
  - The runner, for the record: 4 processors, 15.9 GB, no GPU device, software Vulkan.
  - Still asked of the agent before landing: a window that needs the software GPU under default settings seen to draw on the runner, and the cost of a part that compares GPU pictures with CPU ones.
- 2026-12-22T02:48Z Run 50954380806 (c56ad4fc) passed every job on both architectures, macOS and the compositor's included.
  - drawn-on on the runners: gpu first frame 0.3 s (gpu-software, llvmpipe), cpu 0.1 s; the shipped setting stays on cpu for edgeFade and the test app.
  - Added gpu-pictures (9eefcd16, 32e01142): three screens drawn by lavapipe against the CPU painter; on the remote machine the largest difference was 1 of 255, and the part took 14 s.
  - The reading of what draws a window at the port is in the patch notes (e823b002).
  - origin/main merged: 1287f6ef. Final run 50957309732.
- 2026-12-22T02:49Z The full run on c56ad4fc (50954380806) passed every job on both architectures, macOS and the compositor job included (the port agent, 02:48Z; the coordinator reads the final run itself before landing). The check that a window was drawn by the GPU, on the runners: GPU first frame 0.3 s on software Vulkan, CPU 0.1 s; with the shipped setting both apps stay on the CPU through three appearance changes.
  - New part gpu-pictures (shard 3, 14 s): three entries drawn by the GPU path and by the CPU path and compared; largest difference 1 of 255 on each, no pixel over the tolerance (a channel over 16, at most 0.5% of the pixels); not judged when no capture can be taken.
  - The reading of when a window moves to the software GPU is in the patch notes.
  - main merged (1287f6ef); the final run is 50957309732.
- 2026-12-22T03:09Z Final run 50957309732 on 1287f6ef (main fe66dca9 merged) passed every job on arm64, x86_64, macOS and the compositor.
  - drawn-on: gpu first frame 0.2 to 0.3 s on lavapipe; cpu 0.1 s.
  - gpu-pictures: largest difference 0 to 1 of 255 on all three entries, both architectures.
  - Ready for the coordinator to land; the patched merge and the pin tag are the coordinator's (README step 8).
- 2026-12-22T03:11Z On main (083ccff0, from kit/t042-rebase at 1287f6ef). Read by the coordinator: the final run 50957309732, green on every job (build, unit tests and pictures, conformance, the three behaviour shards and their guard, on arm64 and x86_64; the macOS compile; the compositor job).
  - The fork: tag pin-2026-12-22b on the pinned commit 1ae1efae; its patched branch moved forward to the port by a merge that keeps the port's tree (37bd182b), nothing rewritten.
  - A landing detail: the landing script's scan for attribution lines matched the words 'regenerated without' in the patch notes; a false match, the pattern now matches whole words only.
  - Next: the Mac module rebuilt and the owner's canvas and Tasks app reopened on it; localization stage 2 merges and lands; the image's next pin carries the element changes, gated on what drew a window in the image's own graphics run; the next rebase is a task in two to four weeks.
  - For the owner: spell checking at this pin uses the renderer's own engine (MIT), no longer the MPL-2.0 crate that D211 allowed.
- 2026-12-22T03:20Z The Mac side, looked at by the coordinator: the native module rebuilt at the new pin (2m29s), the owner's canvas and Tasks app reopened on it. Both windows report that the GPU drew them (the Mac's own GPU), the canvas loaded its 291 entries from 56 files, and the Tasks app shows the board. This is the first reading of the ported renderer on a real GPU; on Linux that reading still waits for the image's next pin.
- 2026-12-22T03:20Z checked: A dated branch of the fork with our patches on upstream's head; patches upstream made unnecessary dropped, each with a note.
- 2026-12-22T03:20Z checked: The pin moved; full suites pass on Linux; the canvas checked on the owner's Mac.
- 2026-12-22T03:20Z checked: The patch notes' upstream base updated; the next weekly rebase created as a task.
- 2026-12-22T03:20Z checked: Checked by the coordinator and on main.
- 2026-12-22T03:20Z done

## Result

On main since 2026-12-22 (083ccff0): the renderer's pin is our patches ported onto upstream's head of 2026-12-21 (fork tag pin-2026-12-22b).

What was read by the coordinator before landing: the final run, green on every job on arm64 and x86_64, with the macOS compile and the painter's check against our compositor.

What was looked at after: the Mac module rebuilt at the new pin, the owner's canvas and Tasks app reopened on it (both windows drawn by the Mac's GPU, 291 canvas entries loaded), and an entry rendered off screen and viewed (text, fonts, code colors and a field all as before).

What came with it:
- a table of what proves each patch we carry;
- three new checks: a window forced onto the GPU path is seen to present, three entries drawn by the GPU path match the CPU path within 1 of 255, and word breaks;
- the written reading of upstream's direction (kit/docs/renderer-upstream/2026-12-21.md).

Not verified, and where it will be:
- the GPU path on a real GPU on Linux: the checks run it on software Vulkan only. The image's next pin is gated on what drew a window in the image's own graphics run, then on the lab machine (the OS coordinator).
- the image's elements at the new pin (T299, the image agent).

Follow-ups: the next move is T385 (due 2027-01-04 to 2027-01-18); an app started on a missing bundle shows a blank window (T384, found here).

For the owner: spell checking now uses the renderer's own engine (MIT), no longer the MPL-2.0 crate that D211 allowed.
