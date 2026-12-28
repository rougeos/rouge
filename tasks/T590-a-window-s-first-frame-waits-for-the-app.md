---
id: T590
title: A window's first frame waits for the app's first content
status: done
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-28T03:50Z
---

## Goal

An app's window is presented once with nothing in it before its first content. Measured by the apps side on 2026-12-22, on main, under a compositor on Linux: five starts of five, the first frame empty and the second holding the folder's rows, 51 to 94 ms later (median 68 ms on a plain start). It is the framework's, not Files': the window's first frame is drawn at the first commit, and an app's content comes with a later one.

The owner's rule for Files is that it opens instantly, and a flash of an empty window reads as slower than a window that appears with its content.

To design first, short: what 'has content' means for the framework (the first commit after the launch was delivered and its effects ran, or a sign the app gives), the longest the window is held back before it is shown anyway, and that a close or a second launch during the hold is still served.

## Choice

A window of our apps is first shown with its content, never blank: that is being built (T590), and your rule of 2026-12-22 is its rule. One edge is yours to settle: an app whose start hangs or crashes before it has drawn anything. In a normal start the first content comes about 20 ms after the app begins, so this is only the failure case. The design I had accepted showed the empty window after 1 second, so that the person sees something opened and can close it. That is a blank window, which you said you never want. What should happen then?

1. Nothing is shown until there is content, however long. A start that hangs is then invisible until the dock and the bar show an app that is starting or not responding, which is not built yet (my lean: it is your rule, kept whole)
2. After 1 second, show the window's frame with its material and its close button, drawn by the framework itself, with no app content: not white, and it can be closed. More to build
3. After 1 second, show the window as it is, empty, as today: the one case where a blank window is allowed

Lean: 1

## Answer

- 2026-12-23T06:45Z option 1: Nothing is shown until there is content, however long. A start that hangs is then invisible until the dock and the bar show an app that is starting or not responding, which is not built yet (my lean: it is your rule, kept whole); You're right that we need a mechanism to show an app that hangs in the dock.

## Done when

- [x] A short design, read by the coordinator: what the first presentation waits for, its bound, what an app can and need not say, the cases of a close and of a second launch during the wait
- [x] A check that fails on main: the first frame presented of a started app holds its first content, on both painters and on macOS; a slow app's window is shown at the bound
- [x] The time from start to the first frame with content is no later than main's second frame, measured
- [x] changes.md says it; the apps coordinator is told

## Log

- 2026-12-23T00:32Z A correction to the goal's figures, from the apps coordinator, 2026-12-23: 51 to 94 ms was an earlier series, on a start held for a retry. On main, five plain visible starts showed the empty first frame 36.5 to 85.7 ms before the first rows, median 67.6 ms. An interleaved comparison follows from the apps side.
- 2026-12-23T00:35Z The apps side's measurement (their T589), 2026-12-23, 12 interleaved trials a case under a compositor on Linux arm64 with the CPU painter: the first presented frame held an empty list in 11 of 12 starts on main and 12 of 12 on Files' new opening code, for a home folder and for a named one. From that first presentation to the complete rows: median 44 to 46 ms, at most 52 ms.
  - A reopen in a running Files showed the right rows in its first presentation 36 times of 36: the blank frame is a start's only.
  - Their finding for the design: the app claiming its window before the launch is handled cannot by itself guarantee content.
  - How they measured, for the check here: the scroll recording with named keys, matching encoded frames that were presented by sequence number, with no forced present. Their recipe and fixtures are in their worktree's build folder, untracked.
- 2026-12-23T04:40Z assigned: t486-app-lifetime
- 2026-12-23T04:41Z started
- 2026-12-23T04:42Z The design written, with the kit coordinator's rulings: kit/docs/proposals/first-content.md on kit/t590-first-content.
  - <Window isLoading>, fed by the app's own controller hook; none given, shown at the first commit as today.
  - Bound 150 ms from the window's first commit, counted once; isLoading is for the first content only.
  - The gate: the window opened at release (b), measured first on both painters and macOS; a renderer patch only if b fails.
  - Next: the fixture and a check that fails on main, then the measurement of b.
- 2026-12-23T04:42Z checked: A short design, read by the coordinator: what the first presentation waits for, its bound, what an app can and need not say, the cases of a close and of a second launch during the wait
- 2026-12-23T04:42Z Done-when 1 ticked on the coordinator's reading of the outline and its rulings; the written proposal (9b0e60e32) is for it to read.
- 2026-12-23T04:42Z The design is written (kit/docs/proposals/first-content.md on kit/t590-first-content) and read whole by the coordinator.
  - The coordinator's rulings: the first build is an explicit sign from the app, <Window isLoading>, fed by the app's own controller hook; a window with no such sign is shown at its first commit as today; the sign is for the first content only; the bound is 150 ms from the window's first commit, counted once.
  - Waiting on React's Suspense is written as a possible second step and not built: it changes how apps are told to load data (D209), to agree with the apps coordinator and to show the owner as developer experience first.
  - The window is opened at release, with no renderer patch, if the measurement holds the Done-when; a patch only if it does not, and then it comes to the coordinator first.
- 2026-12-23T04:48Z The fixture and the check: app/firstContent.tsx, first_content.py, part first-content in shard 1 (sway only), 5a262b28f [skip ci].
  - Each drawn frame's content read from the scroll recorder's keys; four checks on both painters, kept and plain: holds, bound, unasked, stays.
  - Remote job 20261223-044826-1db3: the check on main's behaviour, expected to FAIL holds and bound.
- 2026-12-23T04:53Z The check on main's behaviour (remote 20261223-044826-1db3, 15 s): FAIL holds (cpu) and bound (both painters), as it should.
  - Found: the CPU painter draws a frame of nothing before the first commit; the GPU painter's first frame comes about 70 ms after the first render, which hid a 50 ms read on main.
  - So the holds check reads at 100 ms; the unasked check judges frames, not a time.
  - Gate b's measurement started: remote 20261223-045333-2944 (main as today, kept visible, and a start with no window that opens at its content; 12 interleaved rounds a painter).
- 2026-12-23T04:59Z Gate b measured (remote 20261223-045333-2944, 12 interleaved starts a case, a read of 100 ms, times from the backend's start, medians):
  - CPU: content first presented at 132 to 134 ms as today (after a frame of nothing at 6 to 14 ms and one of loading); with b, at 136.8 ms, and it is the first frame. b costs about 3 to 5 ms.
  - GPU (lavapipe in the container): content first presented at 157 to 166 ms as today (loading first at 96 to 102 ms); with b, at 224 ms (max 234). b costs about 60 to 67 ms: the window's surface and the painter's first frame are paid after the content, not beside it.
  - By the Done-when, b passes on the CPU painter and fails on the GPU painter. Not measured: macOS, a real GPU.
- 2026-12-23T05:00Z Gate b measured by the agent on the build machine (12 starts a case, medians): on the CPU painter the rows are first shown at 137 ms against 132 to 134 today, 3 to 5 ms more, and as the first frame; on the GPU painter (a software one in the container) at 224 ms against 157 to 166, 60 to 67 ms more, since the painter's setup is then paid after the content. That fails the task's bound.
  - Also found: on the CPU painter every start shows a frame of nothing before the app's first content, 12 of 12.
  - The coordinator's ruling: gate a (draw, but hold the first present), with a design read first. It also holds every window's first present until the app's first commit, which removes the empty frame for all apps.
  - Not measured: a real GPU, macOS.
- 2026-12-23T05:02Z Kit coordinator's ruling on the numbers (2026-12-23): gate a, not b nor a middle way.
  - Every window holds its first present until the app's first commit (the frame of nothing, a fault, with its own failing-first check on both painters, and a bound for an app whose first commit never comes); a window with isLoading holds until it is false or 150 ms from its first commit.
  - A short design of a in first-content.md first, read by the coordinator before any code; the renderer patch as a file under kit/patches/rune/proposed/; T584's items stay first.
  - Reading the renderer at the pin for where its first frame is presented.
- 2026-12-23T05:10Z Gate a's design written for the coordinator's reading: first-content.md on kit/t590-first-content at 09cf4f810 [skip ci].
  - Two holds: every window until its first commit (bound 1 s), isLoading until false (150 ms).
  - Wayland: frames skipped with a new reason, the surface unmapped until its first buffer; macOS: ordered out until the release.
  - The renderer patch estimated at 150 to 250 lines in about ten files.
- 2026-12-23T05:11Z The coordinator read the design for gate a (kit/docs/proposals/first-content.md on kit/t590-first-content, 09cf4f81) and accepted it, with additions:
  - what is not held is stated and checked (a menu's popup surface, a shell piece's surfaces, every off-screen picture);
  - the time from the release to the first presented frame is measured on both painters, and a proposal comes first if the GPU's is over 16 ms;
  - the 1 s bound for an app whose first commit never comes is accepted with its cost written, and the cold start of Files on the image is read against it before landing;
  - no unit cases in the renderer that nobody may run: the proof is our own checks.
  - It lands after T584 step 3, on top of that pin.
- 2026-12-23T05:14Z The coordinator accepted gate a's design with five additions, written in at 3eadbcde0: what is not held and its checks, release-to-presented measured on its own (16 ms gate), the 1 s bound's cost and the Files cold figure to read, one compositor tried, no renderer unit cases.
- 2026-12-23T05:16Z For the 1 s bound: the OS coordinator measured Files on real hardware (x86_64, a running session): from the unit's start to its bus name owned, 80 to 84 ms cold (page cache dropped) and 36 ms warm. Nothing yet times the first commit or the first presented frame on the image, so two trace lines are added on our side for the image test to read.
- 2026-12-23T05:18Z The owner, 2026-12-22, to the coordinator: "One thing for the compositor and our own app framework: I never want to have a window open blank. We need to have UI painted from the first frame. Of course, for 3rd party apps that slightly out of our control. Though Electron on Mac can decide to keep a window hidden until the content is ready. I hope the same thing will be possible for Electron apps on rouge."
  - This is the rule this task builds, now in the owner's words: every window of our framework is first shown with its content.
  - It changes one thing the coordinator had accepted an hour before: at the 1 s bound the design showed the window empty. That is a blank window; the edge is put to the owner as a question.
  - A decision record (D230) is owed with the answer.
  - Other toolkits' apps are a task of their own (T620).
- 2026-12-23T05:18Z The first-commit and first-frame trace lines (KIT_TRACE_LAUNCH, shipped build), asked by the coordinator for the image test's cold figure: kit/t590-first-traces at 072ba44af [skip ci], from main. Its remote check waits for my queued T584 job.
- 2026-12-23T05:18Z asked: A window of our apps is first shown with its content, never blank: that is being built (T590), and your rule of 2026-12-22 is its rule. One edge is yours to settle: an app whose start hangs or crashes before it has drawn anything. In a normal start the first content comes about 20 ms after the app begins, so this is only the failure case. The design I had accepted showed the empty window after 1 second, so that the person sees something opened and can close it. That is a blank window, which you said you never want. What should happen then? (1: Nothing is shown until there is content, however long. A start that hangs is then invisible until the dock and the bar show an app that is starting or not responding, which is not built yet (my lean: it is your rule, kept whole); 2: After 1 second, show the window's frame with its material and its close button, drawn by the framework itself, with no app content: not white, and it can be closed. More to build; 3: After 1 second, show the window as it is, empty, as today: the one case where a blank window is allowed)
- 2026-12-23T05:27Z Gate a, first build, on kit/t590-first-content at 8f74f8c24 [skip ci]:
  - the renderer's patch, kit/patches/rune/proposed/first-present-hold.patch (15 files, +128 -9): App::hold_first_present(bound), AppHandle::release_first_present, a hold on the window's first-frame state, the two frame gates skipping with FrameSkip::Held, the bound polled with the other first-frame deadlines; Linux only, nothing on macOS and Windows yet;
  - ours: first_content.rs holds every window but a shell piece's and releases it at the first batch with content, unless the window is loading (150 ms, counted once, on a thread of its own); at 1 s with no content the log names the app, and the edge's policy is one constant, keep holding;
  - <Window isLoading> and the batch's loading field;
  - T584's branch merged in for the pin c1ac1d45 the patch is on.
  - Not yet compiled: its remote job waits behind my queued T584 job.
- 2026-12-23T05:28Z First build on kit/t590-first-content (86c3f7c5), not yet compiled: the renderer's patch (15 files, +128 -9) and the backend's hold, with what happens at the 1 s edge in one constant (keep holding, by default, with a line in the journal naming the app).
  - Three changes from the design, ruled by the coordinator: the hold is a setting of the app, accepted; the release is at the first batch that leaves content in the tree, accepted; macOS left undone, not accepted as the end state (it may land second, checked through the hosted macOS job), since the owner's daily app runs there.
  - Proposed line for the review checklist: a window's loading state draws the window's frame and what is known, never an empty window.
- 2026-12-23T05:33Z macOS half written (coordinator's ruling: part of this task, second after Linux), on kit/t590-first-content at d30ff3796 [skip ci]:
  - the patch now 18 files, +188 -12: the window made ordered out when held, ordered front at the release with its first frame in one Core Animation transaction; a reveal while held does not order it in; launchers and panels never held;
  - its check in the workflow's macOS job: os.mac.first-content.first-shown-holds-content (first_content_mac.py, macpointer watch): the window must not come on screen before its first frame, the first render kept back 1.5 s;
  - first-content.offscreen-not-held added; content defined as any node (ruled), with its limit written in the proposal.
  - The coordinator's way for hosted runs: once Linux passes on the build machine, they push the patch to a fork work branch and I pin it. The Linux job waits behind my queued T584 job.
- 2026-12-23T05:51Z First build job 20261223-054117-efe2: the patch did not apply (no patch(1) on the machine, and a path dependency inside kit/ joined kit's workspace), so the parts ran on main's behaviour:
  - as intended on main: holds, bound, first-commit-held fail on both painters; no-empty-frame and offscreen-not-held fail on the CPU painter (its frame of nothing);
  - quit-during-hold was wrong: no app exports a quit action (UnknownAction); now the session's end (SIGTERM);
  - lifetime all PASS on main, early-close included.
  - Job fixed (git apply, the renderer under the repository's build/) and queued again: 20261223-055103-7ca6, with overlay-surfaces added.
- 2026-12-23T06:03Z The trace lines landed on main as 96c35739 (kit run 51255036166 on 072ba44a, read by the coordinator: success on both architectures and macOS, 0 FAIL, no failed stage; the lines are printed in the launches parts, 18 and 7 times). With KIT_TRACE_LAUNCH an app prints first-commit and first-frame in milliseconds from the launcher's start. No check judges the figures: they are for the image's test on real graphics.
- 2026-12-23T06:09Z First real run, build machine job 20261223-055103-7ca6 on 1655be5ac, the patch applied:
  - first-content 36/36 PASS on both painters (20 FAIL on main);
  - lifetime 29 PASS, 9 FAIL, all the early-close family (T569): the window is not shown before content, so the person's early close they stage cannot happen; reported to the coordinator unchanged;
  - release to presented, from bound.*: CPU about 13 ms, GPU about 85 ms (the GPU's first-draw setup paid after the release); a warm-up draw while held proposed;
  - overlay-surfaces and os UNJUDGED there (no compositor build).
- 2026-12-23T06:10Z Merged main into the branch (3aaecf2b0): the landed first-commit and first-frame trace lines now sit beside the hold.
  - A release line is added between them, and each line names the window's hold.
  - first-content.bound reports release_to_first_frame_ms, measured, not judged.
  - Job 20261223-061049-8a07 queued for it (first-content only).
- 2026-12-23T06:15Z The renderer's half is on the fork's work branch first-present-hold (commit f5cda955, tagged), pushed by the coordinator after reading the patch's message and scanning its added lines; its macOS half is not yet built or run.
  - Read from the build machine's job on the patched renderer (reported by the agent, not a hosted run): first-content 36 of 36 pass on both painters; lifetime 29 pass and 9 fail, all cases that stage a person closing a window before its content, which the hold makes impossible on our compositor and on macOS.
  - The coordinator's ruling: those cases stay, run with the hold turned off by the test app (the path X11 and Windows keep); the no-flash case takes the stronger claim with the hold on (never mapped before its first render); one new case asks the app to close during the hold.
  - No warm-up draw is built now: after a hold-2 release the GPU painter's first frame came about 85 ms later on software GL drivers, the CPU painter's about 13 ms. The figure that decides is a real GPU's, read at the laptop trial; a window that never marks itself loading pays nothing new (64 to 74 ms, as on main).
- 2026-12-23T06:16Z Coordinator rulings (#3780) taken:
  - the fork commit f5cda955 (tag first-present-hold-1) pinned in Cargo.toml and Cargo.lock; its tree checked equal to the patch;
  - the early-close cases stay, run with the hold off by the test app (shape of the opt-out asked); null-first.no-flash gets a held form;
  - no warm-up now: the 85 ms is software GL; the limit written in the proposal;
  - close during the hold: our compositor's test close reaches only mapped windows; quit-during-hold covers it.
- 2026-12-23T06:22Z Job 20261223-061049-8a07 on 3aaecf2b0: first-content 36/36 PASS.
  - Release to first frame, from the trace lines: CPU 2 to 4 ms, GPU 16 to 17 ms (software GL), about one frame.
  - The earlier 85 ms estimate was wrong (the bound counts from the first commit); the proposal corrected (d43614671).
- 2026-12-23T06:26Z The early-close checks run with the hold off under KIT_TEST_SHOW_BEFORE_CONTENT, our checks' own variable, named .unheld; null-first.no-flash gets a held form (never mapped before its first render).
  - The launcher keeps the variable from the app's code and its children.
  - Commit d501dfa1f; job 20261223-062612-5106 on the pinned renderer queued.
- 2026-12-23T06:30Z Job 20261223-062612-5106 on d501dfa1f, the renderer pinned at the fork: 71 PASS, 0 FAIL.
  - first-content 36/36 on both painters; lifetime 35, its .unheld cases closing before the app connects, as T569 meant.
  - null-first.no-flash held: mapped 12 ms after the first render; unheld: 1532 ms before it.
  - Not judged there: lifetime.ours (no compositor build). overlay-surfaces was not in the job. The macOS half is not compiled yet.
  - Ready for the hosted run on the coordinator's word; proposed after the T584 train lands, since the two conflict in changes.md and macpointer.swift.
- 2026-12-23T06:31Z The coordinator started the macOS half alone on d501dfa1f (run 51266518582): its first build.
  - The full run comes once the T584 train is on main and main is merged here.
- 2026-12-23T06:45Z answered: option 1 (Nothing is shown until there is content, however long. A start that hangs is then invisible until the dock and the bar show an app that is starting or not responding, which is not built yet (my lean: it is your rule, kept whole)); You're right that we need a mechanism to show an app that hangs in the dock.
- 2026-12-23T06:46Z The owner's answer read (option 1): it is what is built, so no behaviour changes.
  - The switch between keep holding and show is taken out of first_content.rs, and the answer is written in the proposal; committed locally, pushed once the macOS run has ended.
  - Not in this task: a way to show an app that hangs or is still starting in the dock and the bar, which the owner agrees is needed.
- 2026-12-23T06:56Z The macOS half passed its first build (run 51266518582, macos job 13m36s). The same run's Linux jobs failed: conformance and the four behaviour shards, all on motion (scroll bars, press fills, the caret, the switch).
  - By reading, the renderer's patch is the cause: a held frame runs as a covered window's, which marks the window not live, and on the CPU painter nothing marks it live again after the release. So a window draws but its motion stays off.
  - My build-machine jobs ran only first-content and lifetime, so they could not see it.
  - Fix written (six lines, at the release), not built yet. A job comparing the same parts with the hold on and off is running first (20261223-065447-3db4).
- 2026-12-23T06:57Z Main merged locally (afacedfb4, with the T584 train), the pin kept at f5cda955; app-structure, changes.md and the checklist line written.
  - Not pushed: waiting for the macOS run to end, and for the motion fix to be tried on the build machine (its comparison job is queued behind others).
- 2026-12-23T06:58Z Run 51266518582 has ended and is read.
  - macOS judged and passing: os.mac.first-content.first-shown-holds-content, on screen 16 ms after its first frame, with the first render held back 1.5 s.
  - Under our compositor (arm64): lifetime.ours, os.surface and os.window pass; first-content 36 of 36.
  - Failing: only motion and what depends on it (scroll bars and drags on them, press fills, caret, switch), in conformance and the four shards.
  - The merge of main and the docs pushed [skip ci] at 4f4bfb499. The pin there still has the motion fault.
- 2026-12-23T07:12Z Confirmed on one build (job 20261223-065447-3db4 on d501dfa1f): the parts fade and table-columns fail 9 checks with the hold, none with it off (KIT_TEST_SHOW_BEFORE_CONTENT).
  - The fix is being tried over caret, switch, fade, table-columns, main, tables, lists and first-content (job 20261223-071202-5081).
- 2026-12-23T07:50Z The motion fix holds: 493 PASS, 0 FAIL over caret, switch, fade, table-columns, main, tables, lists and first-content (job 20261223-071202-5081).
  - The follow-up patch is with the coordinator for the fork; the tracked patch file holds the whole.
  - Left for the hosted run: prototypes, conformance, and the follow-up's first macOS build.
- 2026-12-23T07:52Z The fork's follow-up is pushed by the coordinator (0a1cf38f, tag first-present-hold-2); its tree equals the one tested. Pinned, main merged (b2051e51b), pushed [skip ci] at 887f88a8f: the head for the full run.
- 2026-12-23T07:53Z The motion fault is fixed: a window drawn on the processor kept its animations stopped after its hold ended. 493 checks pass and none fails on Linux arm64 with the fix.
  - The full hosted run is going at 887f88a8f, both processors and macOS.
- 2026-12-23T08:41Z The full run is green: 51280405072 on 887f88a8f, arm64, x86_64 and macOS, its logs read by the agent: 0 FAIL in every job.
  - The parts the motion fault broke (main, prototypes, lists, fade, table-columns, conformance) pass on both architectures. first-content 36 of 36 on arm64.
  - macOS: the first shown window holds its content, PASS; the flick under reduced motion is judged now, PASS.
  - Unjudged on macOS: the surface half of os.mac after its desktop step. The window does not come back after a press on the desktop. main's last two runs and the train's stop on the same message, earlier in the check, so it is not from this change.
  - Unjudged on x86_64: the parts that need our compositor, not built there.
  - Left: the landing, with the fork's branch moved to 0a1cf38f in the same step.
- 2026-12-23T08:42Z main merged at 2b2d09d6c, pushed [skip ci]: two conflicts, the workflow (both new macOS steps kept) and changes.md. The green run judged the head before this merge; job 20261223-084201-5b4c checks the merged one on Linux.
- 2026-12-23T08:42Z The full run 51280405072 is read by the coordinator: 0 failed on arm64, x86_64 and macOS.
  - main has moved under seven of its files, so the landing waits for one run of the joint tree (kit/joint-train-1223 at 352755f82): main, T590, T539 with T649, T674 with T656 and the shared picture's fix, and T689.
- 2026-12-23T08:50Z The build machine's job on the merged head (20261223-084201-5b4c) was stopped before it ran, at the coordinator's word: the joint tree's hosted run holds that merge.
- 2026-12-23T09:39Z checked: A check that fails on main: the first frame presented of a started app holds its first content, on both painters and on macOS; a slow app's window is shown at the bound
- 2026-12-23T09:39Z checked: changes.md says it; the apps coordinator is told
- 2026-12-23T09:39Z Landed on main at 366af2e78 (run 51289442285 on the joint tree, every job green on arm64, x86_64 and macOS, read job by job).
  - The renderer's pin is 0a1cf38f, tag pin-2026-12-23c; the fork's branch moved forward to it.
  - With the hold, the first frame comes 2 to 4 ms after the content is ready on the CPU painter and 16 to 17 ms on the GPU painter, which was a software one there.
  - Left: the same figure on a real graphics card, at the laptop trial. Item 3 stays open for it.
- 2026-12-23T09:39Z blocked: the laptop trial: the opening time on a real graphics card
- 2026-12-23T09:53Z The apps side measured Files on main with this (T703, 2eda27a39): in 24 of 24 cold starts the first frame shown already holds the folder's list with the right rows; before, 1 of 36.
  - A second window of the same process: 24 of 24 as well. Measured without a graphics card, on arm64; the time on real hardware is the laptop trial's.
- 2026-12-27T21:45Z blocked: The opening time on a real graphics card: read with T2213's pack on the test PC.
- 2026-12-28T03:50Z unblocked
- 2026-12-28T03:50Z checked: The time from start to the first frame with content is no later than main's second frame, measured
- 2026-12-28T03:50Z Read on a real computer from the base's fifteenth image, 20 starts of Files: the first frame shown holds the folder's list in every one, and it comes one refresh of the screen after that content is ready. A frame drawn before the content could not have made a second one come sooner.
- 2026-12-28T03:50Z done

## Result

A window's first frame holds the app's first content, on Linux and on macOS, with a bound for a slow app. On a real computer that frame comes one refresh after the content is ready.
