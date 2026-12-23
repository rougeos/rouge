---
id: T552
title: Keep Files ready after its last window closes
status: done
owner: Files lifetime agent
area: apps
created: 2026-12-22
updated: 2026-12-22T22:05Z
parent: T117
---

## Goal

Use the Kit lifetime support in T486 for Files. Keep the cache and its bounded watches alive after the last window closes, without retaining a closed window in SQLite. Preserve the approved T484 design and D501 quit behavior.

Measure the first visible rows after a folder changes with no window open. Test against generated Linux folders. Separate the in-process test from a real second launch as Kit adds that support.

## Done when

- [x] Windowless start and last close retain a live listing. A close retires only its own key, and quitting with a window preserves its view.
- [x] A reopened window shows the changed listing on the first presented frame. Record median and p95, memory and watch counts, and keep a regression check.
- [x] Check a second launch through the Kit activation path after T486 step 2, including quit and session end.

## Log

- 2026-12-22T17:36Z started: Reviewing the Kit step 1 lifetime API, the D501 close and quit contract and the observable first frame.
- 2026-12-22T17:37Z Merged current main 4b0252e8 into a new worktree at b308afb6. Kit step 1 supports a real windowless start, a Window close and process shutdown. The T486 agent confirmed that onLaunch and production second launches are still in review on a separate branch. Keeping the reopen driver in tests only.
- 2026-12-22T17:38Z Separated process and window lifetimes. The real app declares runsWithoutWindow. A windowless start warms Home without a row. A close retires only the active key. The cache and connection now live until quit or session end. Workspace type checking passed.
- 2026-12-22T17:39Z Added a separate headless test entry. A generated rename must first arrive in the idle cache. The entry then calls the in-process open and times Kit’s presentation callback. The window test records the entire sequence of painted rows, keys, memory and watches. Both local bundles build.
- 2026-12-22T17:39Z Pushed signed 1d7a9ad7 with CI skipped after confirming no running workflow. Linux arm64 proof 20261222-173938-3dfb covers 30 in-process reopens, plus the initial opening from a windowless start.
- 2026-12-22T17:41Z Added coverage using the shipping entry for a zero-window start, idle work and session end. It leaves a saved window behind so the test driver must close each newly opened key without changing that saved view. The current Linux proof queued behind four other jobs, now two.
- 2026-12-22T17:41Z The new rollback test passed, leaving both saved views unchanged through rollback, retiring the new key alone and reopening the original explicitly. All 26 applicable local unit checks passed, one Linux-only skip. Type check and partition passed, 60 parts across four shards.
- 2026-12-22T17:42Z The Linux queue has taken over three minutes. A separate local probe used real SQLite and cache with the Kit host stubbed. Explicit restore, two overlapping open requests, a delayed close of the previous window and shutdown during preload all kept the intended state. This does not measure a rendered frame.
- 2026-12-22T17:43Z The queued job has started. The component and controller checks passed for all 13 Files modules. The Files-specific type check now includes the separate reopen driver.
- 2026-12-22T17:44Z First Linux arm64 proof passed at 1d7a9ad7, 20261222-173938-3dfb. 26 unit and 26 existing real-window checks passed. Windowless startup had no row. All 31 first draws showed 20 correct visible rows in order. Reopen p50/p95 was 16.37/27.16 ms from an in-process request to the Kit presentation callback. The test had waited for the watch to deliver each change.
  - Found a memory concern. Private dirty memory was 36,160 KiB on windowless start, 50,800 KiB after closing the first window and 163,296 KiB after 30 closes. Two watches throughout. Checking the cause before treating the cache as bounded in practice.
- 2026-12-22T17:45Z Signed acd6d7ce adds shipping-entry shutdown, stale-key rollback and worker heap readings. Linux run 20261222-174546-db56 repeats 30 cycles and a second series with no inspect socket, frame trace or tree checks. Asked Kit about a disposable node-count probe. No changes to shared components.
- 2026-12-22T17:46Z Kit confirmed the reconciler forgets only the removed root in its node map and assigned T541 to measure and fix the retained descendants. Shared the exact Files cycle script and measurement method. Local Linux race probe found the old cache snapshot in 30/30 immediate opens after a rename in the same task. All 30 had the right marker by 10 ms. This test covered only the cache and deliberately preceded watch delivery.
- 2026-12-22T17:48Z Handed Kit the tiny fake-host reproduction of retained descendant nodes and the cycle script. Signed 4961a5c3 adds a direct before-and-after comparison for a window open in the same JS turn as a synchronous rename, with 30 warm and 30 racing opens. Started Linux baseline 20261222-174809-8694 before any change to cache freshness.
- 2026-12-22T17:50Z Linux acd6d7ce passed 27 unit and 8 lifetime checks in 20261222-174546-db56. The shipping entry started with zero windows, preserved its selected row on session end and exited cleanly without a window. In-process closes retired their own keys, quit preserved both views. All 31 initial draws showed the right 20 rows after watch delivery. Median and p95 for the 30 reopens were 15.2 and 25.14 ms.
  - Private dirty memory rose from 52,296 to 158,472 KiB after 30 closes with tracing and from 50,996 to 160,292 KiB over 31 without it. Four seconds idle did not release the latter. Both had two watches. No forced GC. Shared controls with T541.
- 2026-12-22T17:50Z checked: Windowless start and last close retain a live listing. A close retires only its own key, and quitting with a window preserves its view.
- 2026-12-22T17:51Z The in-process baseline is running after the Linux queue. An independent cache experiment now compares directory identity, mtime and ctime when pinning a window, using the same bounded refresh and no-follow traversal. No fixed delay or periodic work was added. The same-turn Linux rename probe went from 30 stale snapshots to zero. A watch-suppressed test counts exactly one read on unchanged reopen including initial load, and one more after a rename. Local type check and 27 applicable unit checks passed.
- 2026-12-22T17:52Z Before the fix at 4961a5c3, Linux run 20261222-174809-8694 failed the new first-row check. Immediately after a rename the previous snapshot was still cached, but the real window drew zero rows first all 30 times. No old marker was drawn first. Every settled viewport had the right 20 rows.
  - The first presentation callback for these empty frames took 9.53/19.17 ms median/p95, so it was too early to count as time to correct rows. Warm callback times were 18.61/25.24 ms.
- 2026-12-22T17:52Z Signed 1a48d7d5 validates the pinned folder through the existing request queue. Unchanged snapshots and watchers are reused. Started Linux proof 20261222-175208-ff9f for 30 warm and 30 racing opens plus ordinary Files checks.
- 2026-12-22T17:54Z The 14 Linux cache checks passed at 1a48d7d5. A separate Linux probe paused an initial enumeration, suppressed watch delivery and renamed its result before the open. The pinned window received the new entry in two reads total. The Linux window proof is first in line for a slot. Prepared a separate activation check for the step 2 API and asked Kit about unsupported Open requests.
- 2026-12-22T17:55Z The Linux proof has queued for three minutes, first in line behind two active jobs. No workflow requested. Kit confirmed that Open currently acknowledges dispatch only, with no app-level refusal. Prepared the real activation fixture separately for when step 2 lands.
  - Per Apps, unsupported Open will preserve an existing view and selection or show Home, ignore incoming paths and log only a count. T557 and T558 cover path support and refusal separately.
- 2026-12-22T17:57Z With watches suppressed, a second Linux cache probe replaced a child by a different directory with identical mtime, then by a symlink. The first reopen used the new directory and the second returned an error with no target rows. The remote comparison has now queued over five minutes. Workflow runs are intentionally deferred until the public launch API is in place.
- 2026-12-22T17:59Z After the fix at signed 1a48d7d5, Linux arm64 20261222-175208-ff9f passed all 28 unit, 26 ordinary window and 9 lifetime checks. All 61 windows drew the correct 20 rows from the first frame, including 30/30 immediate reopens after rename, up from 0/30. No empty or old rows. All 61 keys were distinct.
  - Generated Home had 1,000 names. Median/p95 from the in-process open request to Kit’s next presentation callback was 16.45/31.52 ms after watch delivery and 18.39/31.87 ms before delivery. Warm baseline 18.61/25.24 ms, so the median improved in this sample while p95 increased. These timings exclude process launch, physical display latency and any wait for the watch.
  - Home remained watched with two total watch lines. Private dirty memory was 53,848 KiB after the first close and 258,424 KiB after 60. Kit T541 owns the retained descendants. Only the public launch path remains, prepared separately until T486 step 2 lands.
- 2026-12-22T17:59Z checked: A reopened window shows the changed listing on the first presented frame. Record median and p95, memory and watch counts, and keep a regression check.
- 2026-12-22T17:59Z blocked: Waiting for T486 step 2 on main for production Activate, repeated launch preserving the active view, ignored external Open and session end through the real session bus. In-process checks and first-frame comparison passed.
- 2026-12-22T18:09Z Kit T541 found retained descendants in its own 1,000-button test. With the reconciler change the JavaScript heap stayed at 6.5 MB across 30 cycles. This is a separate Kit test and the fix is not on main yet. Compare Files again after that lands.
- 2026-12-22T18:21Z unblocked: Kit step 2 reached main at 8f26d575. Proceed with the real session bus activation, second launch, window and selection checks.
- 2026-12-22T18:21Z Resumed with Kit step 2 from origin/main 9d0ab7df in signed merge 1d5154a2. No conflict. The T559 changes are separate. Checking the production session bus and generated launch files.
- 2026-12-22T18:21Z Generated the three service-files locally. Identity, bundle, app.slice, restart and windowless arguments match. Both launch commands omit the app’s 980 by 600 size and hidden title bar. Kit defaults to 1000 by 760 with a title bar. Reported to the coordinators before image integration.
- 2026-12-22T18:23Z Pushed signed 25a3298d with CI skipped. Linux proof 20261222-182253-52f3 uses a private session bus and the shipping bundle for ordinary and windowless starts, with 15 real second-launch reopens each. The clock starts before the second CLI process and stops on the first Kit drawn frame. Type check passed. Kit T561 tracks the manifest gap, so this check retains the existing explicit window flags.
- 2026-12-22T18:24Z The shared Linux job is first in the queue. Prepared a second isolated session from the exact branch archive locally. Fresh offline install, Files type check and both production and benchmark bundles passed. A long temporary socket path blocked the initial native rebuild, so I shortened it under build and retried.
- 2026-12-22T18:25Z The local headless Linux session passed all 17 lifetime checks. Following a rename the correct rows were visible on the first draw, 51.34 ms from the second CLI after an ordinary start and 49.28 ms after a windowless start, one sample each. Duplicate activation and Open left the selected view intact. Session end kept the new selection.
  - A separate bus check confirmed the same owner PID before and after Open from three states, windowless, already open and explicitly closed. Sway focused Home. Each unsupported Open logged a count and no paths. Shared job has queued nearly three minutes. Repeating locally for a timing distribution.
- 2026-12-22T18:26Z 30 out of 30 real second starts drew the exact two changed rows from the first frame, over the isolated session bus on Linux arm64 at 25a3298d. Median and p95 from spawning the second CLI through the first Kit drawn trace were 51.90 and 65.03 ms after ordinary startup, 57.06 and 63.37 ms after windowless startup. Each mode used 15 immediate rename-and-relaunch cycles, 16 unique keys. These numbers include process startup, not physical display latency. All 17 lifetime checks passed.
- 2026-12-22T18:26Z checked: Check a second launch through the Kit activation path after T486 step 2, including quit and session end.
- 2026-12-22T18:26Z The same local Linux branch archive passed all 28 Files unit and 26 ordinary real-window checks. Verified clean branch and diff. Ready for coordinator review and workflow approval. T562 owns the separate generated-launch defaults.
- 2026-12-22T18:27Z Reviewed the Linux logs, changes and seven signatures. All 30 launches over the session bus showed the right first rows. The measured times include spawning a second command and stop at the first Kit draw. They exclude physical display latency.
  - Started Kit run 51136055502 on 25a3298d at 18:27 UTC and requested x86_64 in addition to arm64. T562 separately tracks the window settings on image launches.
- 2026-12-22T18:27Z blocked: Waiting for both architectures in Kit run 51136055502 and a check from main.
- 2026-12-22T18:38Z At 18:37 UTC run 51136055502 matches 25a3298d including Kit T486 step 2. The arm64 build and compositor passed. Six arm64 test jobs are running. The requested x86_64 jobs follow them.
- 2026-12-22T18:56Z All planned arm64 jobs passed at the 18:56 UTC check, including the four behavior shards and the aggregate. The x86_64 build passed and all six suites were still running. Checking merge timing with Kit.
- 2026-12-22T18:58Z Independent Linux job 20261222-182253-52f3 passed in 64 seconds with all 28 units, 26 window and 17 lifetime checks. The first draw showed the changed rows for all 30 activations.
  - From spawning the second command to the first Kit draw, median and p95 were 37.49 and 42.00 ms after an ordinary start, 36.03 and 39.48 ms after a windowless start. Each mode had 15 samples.
- 2026-12-22T19:03Z At 19:03 UTC GitHub timed out during the status check. Last known result was green arm64 and an x86_64 build with the six suites in progress. Hold until every job can be read.
- 2026-12-22T19:05Z Trial merge with T561 at main e72132b9 passed all 71 checks from a clean offline Linux install, including four actual second starts. The Files scripts still pass explicit window flags here. T562 will test their removal.
- 2026-12-22T19:05Z unblocked: All 17 jobs that ran passed in 51136055502 on 25a3298d, including the x86_64 suites. Merged to main at 4aa9d227c. Checking the installed result.
- 2026-12-22T19:06Z Verified 4aa9d227c from an offline install of the merged sources in a clean Linux session. All 28 unit, 26 window and 17 lifetime checks passed. Read both appearance snapshots and the first-draw traces.
  - The 1,000-entry case showed 20 correct visible rows on the first draw 61 times. Across 30 immediate changes and 30 warmed reopens, median and p95 were 21.62 and 36.74 ms for immediate changes, 24.02 and 36.12 ms warm.
  - The 30 separate CLI activations showed the updated two rows on the first draw. Median and p95 were 47.85 and 55.26 ms after ordinary start, 48.45 and 64.01 ms after windowless start. Includes the second command through the first Kit draw.
  - Two watches remained. Private dirty memory grew from 56,324 to 260,868 KiB across 60 closes. Kit T541 has the measurements. Repeat after the fix lands.
- 2026-12-22T19:07Z done
- 2026-12-22T19:10Z Repeated the 60-close test at main 6ff612896 using the same native build after the T541 reconciler change. All first draws remained correct. The last worker heap sample fell from 63,076 to 28,132 KiB. Private dirty memory still grew from 59,760 to 253,824 KiB, with two watches. Sent Kit the comparison for its native follow-up.
- 2026-12-22T19:22Z Kit T541 reproduced the growth with the 1,000-entry Files case at 45.2 MB after one close and 233.5 MB after 60. About 1.9 MB per close remains allocated out of 3.2 MB of growth. Kit is isolating the list in a second app and will send a revision for the same Files check.
- 2026-12-22T19:48Z Kit is comparing worker heap snapshots at closes 10 and 30 on the generated Files workload after its native change. File an Apps follow-up if the retaining path is in Files.
- 2026-12-22T19:56Z Kit T541 found 11.4 MB and 11.8 MB of live objects in worker snapshots at closes 10 and 30. Only the current directory listing was retained. No per-window accumulation in Files was identified. The effect of collection on process memory remains unverified.
- 2026-12-22T20:13Z Kit T541 isolated the remaining growth after its native fix in uncollected worker memory. The same 1,000-entry Files workload reached 115.5 to 123.5 MB at close 60. A trial collection 50 ms after close left 44.1 MB. It took 8.2 ms at the median, 11.3 ms at most.
  - Recommended cancelling collection as soon as a reopen is requested. Files can be preparing the first listing before it mounts the window. Asked Kit to measure quick reopens across the timer. No change to Files or its cache.
- 2026-12-22T20:13Z Kit chose the deferred worker collection with no heap cap for a separate change after the native fix. Repeat the 60-close Files workload against each main revision. Kit will test reopens on either side of the timer.
- 2026-12-22T20:16Z Kit reported the first T541 change on main at 88012e40. Repeating the original 1,000-entry Files case with its matching native module before Kit changes worker collection.
- 2026-12-22T20:18Z Clean repeat on main 88012e40 with rebuilt native code, arm64 Linux, Node 24.22.3 and Sway 1.11. All 21 lifetime checks passed. Two watches remained. Private dirty memory at closes 1 and 60 was 48,116 and 127,012 KiB. Growth was 59% smaller than at 6ff612896.
  - Worker heap before reopening after closes 1, 10, 30 and 60 was 14,847, 19,954, 30,930 and 48,759 KiB. No forced collection.
  - All 61 first draws showed the correct 20 rows. Median and p95 were 29.18 and 37.78 ms warm, 31.97 and 39.98 ms after immediate changes.
  - All 30 command launches showed the updated rows. Median and p95 were 48.37 and 55.91 ms after ordinary start, 50.65 and 67.96 ms after windowless start. One run to Kit draw or commit. Repeat after the worker fix.
- 2026-12-22T22:03Z Starting the second 60-close memory repeat on candidate 6b4b4ca72. The Kit tree matches 88325d81 and includes the deferred worker collection and cancellation absent at 88012e40. Reusing only cached dependencies for a new isolated build and passive measurements.
- 2026-12-22T22:03Z Kit corrected the landing after a concurrent board update. Verified f4c3e3f58 on origin/main. Its Kit and Files trees match the tested 88325d81. The earlier candidate differs only in task files. Reporting against f4c3e3f58.
- 2026-12-22T22:04Z Kit corrected the landing to f4c3e3f58. Compared all paths and confirmed only five task files differ. The Kit, Files, compositor protocols, manifests and dependency locks are identical. Fresh offline npm ci, type check and both bundles succeeded.
- 2026-12-22T22:05Z Second T541 repeat on f4c3e3f58 passed all 21 checks on arm64 Linux, Node 24.22.3 and Sway 1.11. Fresh production and test bundles, rebuilt native and the original 1,000-entry case. Two watches remained.
  - Private dirty at closes 1 and 60 was 40,384 and 44,832 KiB. Growth was 4,448 KiB versus 78,896 KiB at 88012e40. Worker heap at closes 1, 10, 30 and 60 was 9,663, 9,382, 9,815 and 9,961 KiB. No test-driven collection.
  - All 61 first draws showed the correct 20 rows. Median and p95 to commit were 30.27 and 35.52 ms warm and 30.10 and 36.45 ms after immediate changes.
  - All 30 CLI launches showed the correct rows. Median and p95 to first draw were 55.82 and 57.83 ms after ordinary start and 55.58 and 58.75 ms after windowless start. Both CLI medians increased in this single repeat.

## Result

Merged in 4aa9d227c after all 17 jobs that ran passed on 51136055502. The installed Linux app retained its watches with no window and retired a closed window’s key. Quit and session end preserved the active view.
The first draw showed the right rows on all 30 real second launches. T541 tracks memory growth over repeated closes.
