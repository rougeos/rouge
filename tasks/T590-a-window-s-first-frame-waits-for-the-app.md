---
id: T590
title: A window's first frame waits for the app's first content
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T05:14Z
---

## Goal

An app's window is presented once with nothing in it before its first content. Measured by the apps side on 2026-12-22, on main, under a compositor on Linux: five starts of five, the first frame empty and the second holding the folder's rows, 51 to 94 ms later (median 68 ms on a plain start). It is the framework's, not Files': the window's first frame is drawn at the first commit, and an app's content comes with a later one.

The owner's rule for Files is that it opens instantly, and a flash of an empty window reads as slower than a window that appears with its content.

To design first, short: what 'has content' means for the framework (the first commit after the launch was delivered and its effects ran, or a sign the app gives), the longest the window is held back before it is shown anyway, and that a close or a second launch during the hold is still served.

## Done when

- [x] A short design, read by the coordinator: what the first presentation waits for, its bound, what an app can and need not say, the cases of a close and of a second launch during the wait
- [ ] A check that fails on main: the first frame presented of a started app holds its first content, on both painters and on macOS; a slow app's window is shown at the bound
- [ ] The time from start to the first frame with content is no later than main's second frame, measured
- [ ] changes.md says it; the apps coordinator is told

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
