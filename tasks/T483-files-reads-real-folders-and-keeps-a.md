---
id: T483
title: Files reads real folders and keeps a bounded cache current
status: done
owner: Files cache agent
area: apps
created: 2026-12-22
updated: 2026-12-22T18:00Z
parent: T117
---

## Goal

Build the nonvisual folder reader and watched cache for the first read-only Files window. Compare a cold folder, navigation to a likely child and a new window with cached Home. Test only generated fixtures.

## Done when

- [x] Show every entry and serve a warm listing synchronously. Update after directory changes and bound speculative work.
- [x] Report an isolated measurement, limits and checks, including closing all readers and reopening.

## Log

- 2026-12-22T13:20Z started
- 2026-12-22T13:20Z Agreed on a Home-relative, synchronous snapshot and explicit asynchronous preload API with the app team. Checking watcher lifetime, invalidation and reader-free reopening on generated folders.
- 2026-12-22T13:23Z Five tests passed on generated fixtures, including delayed reads under mutation, rename and replacement, reader-free updates, symlink rejection and rapid hints. Strict TypeScript passed. Checking watch failure and retained-entry limits before the final measurement.
- 2026-12-22T13:23Z Signed commit 60506ff0 on kit/files-cache. Seven fixture tests and strict TypeScript passed on macOS. Caps of three reads, 16 watches and 20,000 retained entries, with full listings while visible. No push or workflow.
  - 100 generated runs, median and p95 in microseconds. Home cold cache with 1,001 entries 471 and 657. First click to ready with 1,000 entries 478 and 951.
  - Preloaded child lookup 0.17 and 0.54. Home lookup and subscription after all readers left 1.00 and 2.38. Filesystem buffers may be warm. No window rendering, Linux path or full integration checked.
- 2026-12-22T13:23Z checked: Show every entry and serve a warm listing synchronously. Update after directory changes and bound speculative work.
- 2026-12-22T13:23Z checked: Report an isolated measurement, limits and checks, including closing all readers and reopening.
- 2026-12-22T13:28Z Continue with the Linux directory reader and watcher checks while the owner considers the window layout. This work uses only generated data.
- 2026-12-22T13:28Z Checking Linux watch behavior with simultaneous warm listings, idle readers and a moved parent on the local test machine.
- 2026-12-22T13:28Z All seven tests passed on Linux. Eight idle watches stayed distinct while descriptors were reused. A new test reproduced stale child content when its watched parent moved and Home was absent from the cache.
- 2026-12-22T13:30Z The moved-parent test now passes on Linux and macOS. Immediate updates across eight watches sometimes drop events on macOS. Checking a metadata fallback and a reader handoff for oversized Home.
- 2026-12-22T13:31Z Signed 4754a78f. Nine tests pass on Linux arm64 and macOS, strict TypeScript passes. On macOS the cache rechecks watched folder metadata every two seconds after occasional missed change events. Linux uses events. Moving a watched parent now invalidates its subtree.
  - A generated Home with 20,001 real entries retained the same snapshot while handing a startup subscription to the window, then evicted on last unsubscribe. Read and handoff took 8.65 ms on macOS.
  - 100 Linux runs on the shared project mount, median and p95 in microseconds. Cold Home 1384 and 2288. Child hint to ready 1501 and 2384. Preloaded lookup 0.33 and 0.79. Reopen after no readers 1.75 and 5.54. Cold Home median reached 5577 in another run. Cache only, no UI timing.
- 2026-12-22T13:41Z The Linux reader and watcher fixes are included on the Files window branch. Its app type check caught and corrected the newer Promise API for the ES2023 target. Waiting for the combined landing after T484.
- 2026-12-22T15:13Z The T495 review identified two cases to reproduce before landing. A restored deep folder may have no watch on its immediate parent. A warm folder can already be refreshing when opened.
  - Assigned targeted checks and fixes in the cache while T484 checks the real window. Measure whether an unchanged listing can retain its existing rows.
- 2026-12-22T15:13Z unchecked: Show every entry and serve a warm listing synchronously. Update after directory changes and bound speculative work.
- 2026-12-22T15:14Z Three regression tests failed on the original Linux arm64 cache. A restored a/b/c kept old rows after a/b moved. A new reader saw a stale listing during a held refresh. An identical refresh replaced all objects.
  - Coordinated a separate existing-reader option with the Files agent.
- 2026-12-22T15:15Z The first fix passed 12 cache tests on macOS and Linux arm64. Periodic identity checks now reopen deep paths through the bounded reader. The Linux replacement test observed new rows after 2.01 seconds.
  - The app type check resolved the main checkout’s older Table package. Checking against the local branch separately.
- 2026-12-22T15:16Z macOS generated test with 1,000 entries. Thirty unchanged refreshes kept the snapshot and sent zero notifications. One insertion sent one notification and retained all 1,000 existing row objects.
  - The Files type check passed with the worktree’s Table mapped explicitly. Both 12-test suites passed again, including a waiting reader and identical refresh.
- 2026-12-22T15:16Z Signed local handoff 012a2bf3 on kit/files-cache-review from 8bf06c92. Both final cache suites passed 12/12, as did the type and whitespace checks.
  - Linux arm64, 100 generated samples, p50 and p95 in microseconds. Cold Home 3218 and 3984. Hinted child lookup 1.08 and 1.79. Home lookup plus subscription 7 and 16.
  - Deep fallback rechecks metadata every two seconds. It cannot see an unreported move until that check. No UI or T486 timing measured.
- 2026-12-22T15:16Z checked: Show every entry and serve a warm listing synchronously. Update after directory changes and bound speculative work.
- 2026-12-22T16:59Z blocked: The Linux cache changes are included in d2165f81. Waiting for the T484 workflow and landing on main.
- 2026-12-22T17:59Z unblocked: Merged to main at 02a85204 after all jobs passed in 51116698218, including the x86_64 retry. Checking a clean install of that commit.
- 2026-12-22T18:00Z A fresh install of main at 02a85204 passed all 26 Files tests on Linux arm64, including the watcher cases, bounded reads, stable snapshots, current listings after a missed ancestor move and the cold path for oversized folders.
- 2026-12-22T18:00Z done

## Result

The real directory cache is on main in 02a85204. It keeps warm listings synchronous and follows changes. The Linux tests passed on a clean install.
The initial budget is three concurrent reads, 16 watches and 20,000 entries. An oversized directory stays complete while visible. A missed ancestor move can take up to the two-second fallback check. T552 covers keeping the process alive.
