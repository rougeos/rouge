---
id: T1388
title: Apps — Verify Store, Files and Settings with the new storage reader
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T13:25Z
parent: T118
---

## Goal

Check the twelfth joint build against the reviewed changes to Store visits and catalog search, interrupted transfers in Files and disk usage in Settings. Include Kit’s new storage types where available.

Separate the measured controller results from the installed image and the screens under design.

## Done when

- [x] Check the proposed changes together on Linux arm64. Compare service calls and results with the previous build and check disk accounting on incomplete reports.
- [x] Verify both Linux results on the accepted revision, compare the exact inputs on main and identify anything still outstanding.

## Log

- 2026-12-24T10:22Z started
- 2026-12-24T10:22Z Kit took 83c171e12 and dd17795b1 for the twelfth build. Reviewing the search and disk changes on the same app sources with the storage interface from T1379.
- 2026-12-24T10:23Z On 1bd7fb761 with the T1379 package interface at b30bb78a3 and the four patches, the combined Apps tree is c4507496d. The arm64 Linux check took 26 seconds with no queue. Strict types and all five app structure checks passed.
  - 681 tests passed with one decoder skip. The 46 mounted Store results were byte identical to the earlier candidate, and the 24 restart and 23 removal trials matched. All 156 storage combinations passed. The 18 Files placement cases and nine Preview frames still agree.
- 2026-12-24T10:23Z checked: Check the proposed changes together on Linux arm64. Compare service calls and results with the previous build and check disk accounting on incomplete reports.
- 2026-12-24T10:26Z Added T1387 to the combined comparison. Linux arm64 passed 683 tests with the single decoder skip. All recordings and disk cases matched. Sent Kit the five verified commits. With T1379 the expected Apps tree is f7447350b.
- 2026-12-24T10:26Z blocked: Waiting for the next Kit build after 1bd7fb761, results on both Linux targets and comparison with main. Settings requires T1379.
- 2026-12-24T10:26Z Kit accepted the four Files and Store changes. Settings follows the storage reader if its x86_64 failure is resolved in time. Otherwise it will be in the following build.
- 2026-12-24T10:29Z Replayed the signed sequence in order. Before T1384 the expected Apps tree is ef761f7f9 with 827 applicable checks. After it the tree is f7447350b with 837. Confirmed that the earlier 72 named additions remain in the local test set alongside the new 19 or 29.
- 2026-12-24T10:31Z Checking the installed Store entry from the current image pin against the next four signed changes with generated service replies. T1352 supplies the comparison, including a second reader of the pending jobs. No live installation.
- 2026-12-24T10:32Z The installed Store entry from 076c9059f and the next Store tree gave identical outcomes and requests in all 25 single-reader and 18 two-reader cases. Both observers saw Install, Update and Remove start and settle once in both success orderings.
  - This used the production bundle and simulated replies on local sockets, separate from the T1349 image test.
- 2026-12-24T10:36Z T1391 and T1395 can join the run independently of Kit storage. I checked the combined candidate in Linux arm64. Strict types passed and 693 tests passed with one platform skip.
  - The seven new Files cases passed three more times. All 46 Store recordings matched. The 23 removal checks, 24 restart scenarios and 156 account combinations passed.
- 2026-12-24T10:45Z Allow only the checked Files guide update from 0ff6925d3 in addition to the signed Apps changes. T1400 goes with T1391 and raises the local applicable test count to 694.
- 2026-12-24T11:02Z T1409 at f6025c70b also fits after the other eight. The direct trial produced Apps tree 0daa5d4e8 including the guide. It passed 698 applicable tests on Linux arm64 and all 96 mounted transfer comparisons.
- 2026-12-24T11:07Z T1411 follows T1409 with 942ab1ebc. With all ten changes and the guide, the Apps tree is ac67ac04e. On Linux arm64, 701 tests passed and one was skipped. The 144 transfer comparisons passed.
- 2026-12-24T11:10Z At 11:09 the Kit mailbox had seven undelivered messages, including the T1373 result sent at 10:59. The next combined build has not started. Keep a comparison for the subset without T1379 so the disk reader need not hold the other changes.
- 2026-12-24T11:11Z I checked all eight combinations with and without the guide against the named tests. With T1409 and T1411 present, expect 845 applicable app tests before disk storage and 855 with it, including 119 new cases. No shared run has started.
- 2026-12-24T11:24Z T1414 at 00bf00a32 follows T1411. I compared the Apps tree for all eight combinations of the earlier changes and the guide. With all eleven changes and the guide the tree is 87eec0eda. My local arm64 run passed 859 tests with two skips. Without T1384 expect 849 passes.
- 2026-12-24T11:26Z At 11:25, the last build had been green for 26 minutes. The Kit mailbox is offline and the next branch does not yet exist. Preparing one Apps run on top of that successful head, without the blocked disk reader. This leaves the Kit landing to its coordinator.
- 2026-12-24T11:26Z unblocked
- 2026-12-24T11:26Z Started a single build for both Linux targets on kit/t1388-apps at 59361cc84. This includes ten signed changes on top of 1bd7fb761 and no changes outside apps. Its Apps tree af9d2c534 matches the local comparison for 849 tests, including 113 additions. T1384 remains separate.
- 2026-12-24T11:27Z Kit run 51575184298 started at 11:26 UTC on 59361cc84. The plan confirms x86_64 after arm64. The last build took 50 minutes. Check for a missing result once at 12:26 UTC.
- 2026-12-24T11:27Z blocked: Run 51575184298 is in progress. Compare both targets and the landing. The separate disk reader awaits T1379.
- 2026-12-24T11:50Z Read job 159407984352 on 59361cc84. On arm64 all 849 applicable Apps tests passed and two cases for an absent picture helper skipped. All 113 expected additions appeared once. The changing folder check used 1.6 percent of a core.
  - I read all 65 Files checks in 159407984426. All three competing opens drew the correct first rows. None showed empty or stale content. The x86_64 build started after arm64.
- 2026-12-24T12:17Z unblocked: Both targets completed successfully on 59361cc84.
- 2026-12-24T12:17Z Read the remaining jobs in run 51575184298. Job 159421518760 on x86_64 passed all 849 applicable tests. All 113 additions ran once. Two absent-helper cases skipped. The changing-folder check used 1.7 percent of a core.
  - Job 159421518959 passed the same 65 Files checks as arm64, including three correct first draws and no stale or empty rows. The run finished within 50 minutes.
- 2026-12-24T12:17Z blocked: Awaiting comparison on main. T1426 checks an independent way to land the fourteen changes that work with the current framework. T1384 remains outside both builds.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z blocked: The fourteen independent changes passed and landed through T1426 in 6f1f9640f. Still waiting for Preview T1367 with the T426 interface and Settings T1384 with the T1379 account reader.
- 2026-12-26T13:25Z T1426 landed the independent files. The remaining reviewed inputs now match main in 604d05e9f and 0b08482bb. Run 51946648963 on e9c5898f6 passed 881 app tests with two expected helper skips per target, 65 Files checks and the two-window case. Both storage checks used the published Kit types.
- 2026-12-26T13:25Z checked: Verify both Linux results on the accepted revision, compare the exact inputs on main and identify anything still outstanding.
- 2026-12-26T13:25Z done

## Result

Closed the comparison with main after checking the Preview window and Settings calculations on both Linux architectures. A live storage report and an installed session check remain separate.
