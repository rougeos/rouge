---
id: T552
title: Keep Files ready after its last window closes
status: in-progress
owner: Files lifetime agent
area: apps
created: 2026-12-22
updated: 2026-12-22T17:59Z
blocked: Waiting for T486 step 2 on main for production Activate, repeated launch preserving the active view, ignored external Open and session end through the real session bus. In-process checks and first-frame comparison passed.
parent: T117
---

## Goal

Use the Kit lifetime support in T486 for Files. Keep the cache and its bounded watches alive after the last window closes, without retaining a closed window in SQLite. Preserve the approved T484 design and D501 quit behavior.

Measure the first visible rows after a folder changes with no window open. Test against generated Linux folders. Separate the in-process test from a real second launch as Kit adds that support.

## Done when

- [x] Windowless start and last close retain a live listing. A close retires only its own key, and quitting with a window preserves its view.
- [x] A reopened window shows the changed listing on the first presented frame. Record median and p95, memory and watch counts, and keep a regression check.
- [ ] Check a second launch through the Kit activation path after T486 step 2, including quit and session end.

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
