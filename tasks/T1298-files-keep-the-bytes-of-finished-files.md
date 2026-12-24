---
id: T1298
title: Files — Keep the bytes of finished files visible after Stop
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:15Z
parent: T797
---

## Goal

In T1294 a completed 32,768-byte file remained at the destination when Stop arrived between files. Both readers showed zero bytes. Keep the amount that the producer confirms across cancellation, retry and a late conflict.

Keep the existing handling of regular files and moves. Do not change the folder design, release folder commands or decide the fate of a partial folder.

## Done when

- [x] Exercise Stop directly, through Quit and while a conflict reply is arriving. Count only confirmed bytes. Keep other jobs, registration, stale controls and speeds independent.
- [x] Repeat the T1294 Linux case. Review regression checks, types and structure, then verify on the shared build on both Linux targets before landing.

## Log

- 2026-12-24T07:03Z started
- 2026-12-24T07:04Z Using the signed T1237 queue on 81b3b9c54. I will exercise direct Stop with a second active copy and a delayed conflict on Retry through Quit, first against the unmodified code. T1294 stays intact for independent comparison.
- 2026-12-24T07:04Z Both new tests failed on the unmodified queue as expected. Direct Stop showed zero rather than the 100 confirmed bytes. A late conflict on Retry during Stop All kept the previous 40 and lost the new 60.
- 2026-12-24T07:05Z Count explicit, validated cumulative writes on a stopped copy before suppressing any late conflict. Completed copies use their own receipt. Partial progress and moves add no canceled credit.
  - Files types and structure passed across 40 source files. All 120 Linux arm64 transfer checks passed. An independent copy of the T1294 replay matched disk in 11 pairs with 134 filesystem checks and seven corrected byte counts.
  - The two-file patch is ready for review. The combined build on both Linux targets remains pending.
- 2026-12-24T07:05Z checked: Exercise Stop directly, through Quit and while a conflict reply is arriving. Count only confirmed bytes. Keep other jobs, registration, stale controls and speeds independent.
- 2026-12-24T07:05Z blocked: Waiting for Apps review, then the shared Kit run on both Linux targets and landing.
- 2026-12-24T07:06Z Reproduced zero and 40 instead of 100 with the new tests on the old queue. Reviewed and signed 255a5cd59. Repeated all 120 transfer checks, strict types, structure and the 11 pairs on arm64. All 134 disk comparisons passed. No change to file operations or a choice about clearing partial results.
- 2026-12-24T07:06Z blocked: Awaiting the joint Linux checks on both architectures and landing with Kit.
- 2026-12-24T07:07Z Kit accepted the fix as 958e4bf1c in the next tree. Compared both files and the full patch with the signed commit. They match. Both hosted results are still pending.
- 2026-12-24T08:15Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:15Z checked: Repeat the T1294 Linux case. Review regression checks, types and structure, then verify on the shared build on both Linux targets before landing.
- 2026-12-24T08:15Z done

## Result

Stop retains the bytes of finished files. The disk replay covered the last completed child and a conflict during Retry. Partial-file policy remains separate.
