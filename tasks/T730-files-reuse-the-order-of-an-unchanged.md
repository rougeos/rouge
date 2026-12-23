---
id: T730
title: Files — Reuse the order of an unchanged folder across views
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:13Z
parent: T729
---

## Goal

T729 avoided 64 of 96 sorts by reusing one unfiltered order and its exact-name index per immutable listing. Apply the measured approach to Files. Give Open and Save the same synchronous preparation without sharing searches, navigation, selection or drafts.

Keep the current rendering and locale rules. Retain no snapshot after the cache and the last reader release it. No change to what goes on disk or to the folder cache limits.

## Done when

- [x] Share one unfiltered order for an identical successful snapshot, direction and collator. Exclude pending or failed reads and searches. Preserve stable ordering and exact keys.
- [x] Check the browser and concurrent dialog controllers on generated folders. Cover search, reversed order, replacement, cancellation and cache eviction. Confirm that different choices cannot affect one another.
- [x] Measure actual sort counts, preparation time and retention using the app code on Linux. Compare single cold reads and warm pairs. Review and land after both architectures pass.

## Log

- 2026-12-23T10:40Z started: Implementing the approved one-result order and index in a local Files branch from T720. Keeping search per view and checking retention and controller behavior with generated inputs.
- 2026-12-23T10:41Z The browser now memoizes a read-only pair of ordered rows and exact-key index per view. Successful unfiltered listings reuse only the last result for the identical snapshot, direction and collator. Searches, pending views and errors bypass the shared result.
  - Typecheck and all 67 applicable earlier macOS tests passed. T728 confirmed its unchanged browser baseline remains independent. Preparing direct behavior checks and an isolated Linux comparison with actual sort counting.
- 2026-12-23T10:42Z All four new checks passed on macOS. The full Files set passed 71 of 83 with 12 platform skips. The generated browser, Open and Save used the identical prepared result, then chose separate search, sort and selection values. Cancelling Open left the Save name intact.
  - Eviction followed by replacing a file with a same-named directory gave a fresh index. Equal labels kept their original order and exact byte keys. A different collator, direction, error or pending read could not draw on a previous result. Linux arm64 tests and timing share a single queued slot with a seven-minute deadline.
- 2026-12-23T10:42Z checked: Share one unfiltered order for an identical successful snapshot, direction and collator. Exclude pending or failed reads and searches. Preserve stable ordering and exact keys.
- 2026-12-23T10:42Z checked: Check the browser and concurrent dialog controllers on generated folders. Cover search, reversed order, replacement, cancellation and cache eviction. Confirm that different choices cannot affect one another.
- 2026-12-23T10:43Z Signed 719a0c0ec on kit/t730-files-order from T720. No merge-tree conflicts against 485a8794c, T711, T713, T715, T716 or current main individually. No changes to the live preview or folder cache.
- 2026-12-23T10:44Z Linux tests and timing are still waiting on the shared local lock after two minutes, with the original deadline of 10:49:33 UTC. T728 reports the baseline was unchanged. No second job.
- 2026-12-23T10:48Z The Linux call is still waiting for the shared slot after six minutes. No worker has started. Keeping the original deadline and combining any necessary repeat with the independent T732 focused checks.
- 2026-12-23T10:50Z The first bounded call ended after seven minutes before getting a shared slot. The next local call combines this production measurement and T732’s focused tests in the same checkout and slot, deadline 11:02 UTC. No second build.
- 2026-12-23T10:50Z Reviewed 719a0c0ec. The new helper orders a copy and uses the original filename keys. Only the last unfiltered result is shared for each successful snapshot. The search, selection and draft remain local to their view. Linux measurement is queued with T732.
- 2026-12-23T10:53Z Linux arm64 Node 24.22.3 completed the combined focused run. All 18 checks passed in 0.46 s. Eight fresh processes per size, mode and consumer count, cold then warm over a private memory filesystem. The unchanged comparator and index were taken from 1c6cc68d1. Counted actual sort calls during preparation.
  - All 64 paired requests got identical snapshots. Baseline 96 sorts, 719a0c0ec 32 sorts and 64 hits. For 12,000 rows, median first single read 31.08 vs 25.78 ms. Two together took 48.29 vs 32.04 ms cold and 34.99 vs 1.47 ms warm. Median warm pair thread CPU fell from 34.74 to 1.29 ms. One warm shared pair took 102.45 ms despite no sort, so the worst response still needs work.
  - For 128 rows, median first single read 3.13 vs 3.24 ms, warm pair 1.85 vs 1.42 ms. Idle retained heap grew by about 0.55 MiB at 12,000 entries and 6 KiB at 128. With two results held, the large shared pair used 0.55 MiB less. After cache close and garbage collection both snapshot and index were released in every case. No window, portal or renderer work measured.
- 2026-12-23T10:53Z blocked: Local app changes and Linux measurements submitted. Pending review and the combined hosted checks.
- 2026-12-23T10:53Z Independently checked the 128 Linux observations. Across 64 matched pairs, sorts fell from 96 to 32. Two dialogs on 12,000 entries took a median 48.29 ms before and 32.04 ms after on cold use. Warm reuse took 34.99 ms before and 1.47 ms after. The large listing retained about 0.55 MiB extra while cached.
  - The shared warm group included a 102 ms outlier. These are controller timings under load, before rendering.
- 2026-12-23T10:53Z blocked: Local review passed. Waiting for the combined Kit run on both architectures. Keep this commit independent of the T732 panel change.
- 2026-12-23T11:18Z blocked: Kit and Files are running together in 51318282845 on 7dd7e526d. The Files tree matches the reviewed branch. Awaiting the results for both Linux architectures and Kit T102 on main.
- 2026-12-23T11:30Z An isolated integration of the Files views and thumbnails on macOS saw file instead of directory at folderRows.test.mjs line 71 once. The unchanged test passed alone, as did the entire unchanged rerun. Tracing stale versus evicted in a separate generated fixture, keeping the existing workflow and branch unchanged.
- 2026-12-23T11:32Z Reproduced in a separate Mac trial on 24736d866 by delivering a harmless watch event just before the eviction loop. A new reader saw no snapshot while a current reader still saw the original. The existing loop stopped after zero new folders. With the replacement event still undelivered, the final check saw file and failed.
  - Asking for the current reader’s snapshot in the guard and postcondition forced 16 intervening folders and actual eviction. The replacement then showed directory. A negative control that deliberately reused the first snapshot index still failed while the cache itself correctly reported directory. The final assertion is unchanged. No production edit.
- 2026-12-23T11:34Z Signed e4e4e9a0d locally on kit/t730-eviction, parent 24736d866. Only folderRows.test.mjs changed. Three isolated checks passed on macOS. The unchanged replacement assertion still caught a deliberately reused index. No push or change to the active workflow.
- 2026-12-23T11:34Z Reviewed the deterministic reproduction. A refresh can hide the Photos snapshot from a new reader with zero intervening folders. The corrected check requires actual eviction after 16 folders. Reusing an obsolete index on purpose still fails. The correction will be a separate test-only commit.
- 2026-12-23T11:52Z Kit started joint workflow 51324320934 at 11:46 UTC. Verified that cf5e0f863 includes 0c180092d, T681 with its timeout, T102, T726 and the test correction in e4e4e9a0d. Both app trees match the submitted source. Check the individual results by 12:31 UTC.
- 2026-12-23T12:15Z blocked: The initial 92 Files cases passed on both architectures in 51318282845. The test correction in e4e4e9a0d is still running in 51324320934. Kit T102 has to land first.
- 2026-12-23T12:38Z Read 51324320934 on cf5e0f863. All 19 executed jobs succeeded, seven skipped. Both Linux targets passed 130 Files and 15 Preview cases with one configuration skip in each app. The corrected folder eviction check passed in both logs. Waiting on the Kit dependencies before integration.
- 2026-12-23T13:12Z checked: Measure actual sort counts, preparation time and retention using the app code on Linux. Compare single cold reads and warm pairs. Review and land after both architectures pass.
- 2026-12-23T13:13Z done

## Result

Landed shared ordering and the eviction check in 3a82ed5f3. On 12,000 entries the Linux trial cut median preparation for a warm pair of dialogs from 34.99 ms to 1.47 ms. Keeping the order cost about 0.55 MiB.

The corrected eviction test passed on both Linux architectures.
