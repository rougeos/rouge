---
id: T1395
title: Settings — Calculate application storage from one app reading
status: done
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1129
---

## Goal

T1392 reproduced a newer 25-byte private data reading disappearing behind an older 20-byte disk reading. The disk and application services publish independently. A missing disk figure must not suppress valid application sizes.

Give the existing app calculation an input from only the application measurement. Keep both program lists, starting copies, runtimes, private data and cache figures together. Keep the current combined samples working without a second copy of the calculation.

## Done when

- [x] Exercise a missing and smaller disk report, independent disappearance and replacement, partial lists, preserved data after removal and the same app installed again. Count private usage once and keep an unknown amount distinct from zero.
- [x] Review the nonvisual change and existing reports, then read both Linux results and compare with main. Keep changes to the actual service, its format and the Settings window separate.

## Log

- 2026-12-24T10:30Z started
- 2026-12-24T10:31Z Keeping the old combined checks and the independent app answer on the same appUsage path. Running the 14 original cases first, then the new cases with and without T1384.
- 2026-12-24T10:33Z Initial replay passed. The independent app function preserved 25 private bytes and the 50-byte program estimate without disk capacity. All 3,600 comparisons of the combined calculation matched the original.
  - Strict Settings types passed alone and with T1384 and T1379. All 70 replacement orders passed with the exported calculation.
- 2026-12-24T10:34Z checked: Exercise a missing and smaller disk report, independent disappearance and replacement, partial lists, preserved data after removal and the same app installed again. Count private usage once and keep an unknown amount distinct from zero.
- 2026-12-24T10:34Z Two local arm64 replays passed. Base had 14 tests. The candidate passed 17 Settings tests and two private checks. The combined copy with T1384 and T1379 passed 34. The 70 event orders produced 250 matching intermediate states with the public function.
  - The two-file patch has SHA-256 2e7e38ae0f3858a01c5ff9afd6a7a0a244b94864e2022289693c575097ae86ba. Replay with bash build/t1395/replay.
  - Keep one coherent app answer. A stale program list inside the same reply could still mislabel a reinstall. Missing and partial counts remain unknown for arithmetic.
- 2026-12-24T10:34Z blocked: Waiting for Apps review and both Linux targets. The service and screen remain separate.
- 2026-12-24T10:35Z Reviewed the independent reading and the old combined result. The app calculation uses only its own total and still needs whole inventories before it reports retained data.
  - Signed d767ace13 for Kit review. In my Linux arm64 trial all 693 applicable checks passed, including the three additions. The native decoder was unavailable. All 46 Store recordings matched.
- 2026-12-24T10:35Z blocked: Awaiting the combined Kit checks on both Linux targets and comparison with main.
- 2026-12-24T10:36Z The final combined arm64 rerun also passed 693 checks and 156 generated account combinations. To clarify the skip in both trials, the test for a system without picture support does not apply on Linux.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified d767ace13 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Review the nonvisual change and existing reports, then read both Linux results and compare with main. Keep changes to the actual service, its format and the Settings window separate.
- 2026-12-24T12:37Z done

## Result

Settings can calculate app data, cache, programs and shared runtimes from the app reading independently of disk totals. The live account service and Storage window remain separate. Landed in 6f1f9640f.
