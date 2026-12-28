---
id: T2259
title: Files — Keep a waiting copy in the queue through a brief database lock
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T03:10Z
parent: T856
---

## Goal

In T2250 a third copy disappeared from the live queue when another writer held the database. Keep its place for one short wait if the claim could not even begin.

Ask the host again and require the same live request and a successful claim before starting. Leave moves, uncertain writes and restored history alone.

## Done when

- [x] Cover the first lock and a second refusal with two readers. Check the order and count of actual starts.
- [x] Check changed requests, host refusal, cancellation, Stop and Finish with T2258. Reopening must start nothing.
- [x] Review the nonvisual change, read the Linux results on both architectures and land with Kit.

## Log

- 2026-12-28T00:49Z started: Reviewing the one-wait claim path on signed T2258 with FIFO and fresh host authorization for each start. The Mac is at warning pressure, so local tests will wait.
- 2026-12-28T00:51Z The sparse branch kit/t2259-transfer-claim starts on signed 48aeb8007. T2250’s source changes fit that queue.
  - Using two running copies and two waiting to check start order in both readers, including the deferred pass under a second refusal. Rechecking Finish with the pending answer writes.
- 2026-12-28T00:51Z Two new tests failed on the signed queue and passed after the change. Both readers kept the third copy queued through 99 ms. When the writer released, the third and fourth started in order. With persistent contention both remained unstarted and there was no further claim.
  - The first combined run preserved both T2258 answers and the waiting copy across all six callback orders. Checking the remaining host and reentry boundaries.
- 2026-12-28T00:51Z checked: Cover the first lock and a second refusal with two readers. Check the order and count of actual starts.
- 2026-12-28T00:53Z I reproduced both failures on 48aeb8007 and repeated the fixed tests. The Files type check and 88 local checks passed. One Linux process test is still to run.
  - The 38 guard cases and 23 trials with result writes covered 122 fresh opens. No transfer ran again.
- 2026-12-28T00:54Z A stress case delivering the wait callback synchronously inside a host update could grant the queue another wait. The queue now carries the one-wait limit through that scheduling pass. The same simulated callback gives two claims for the third copy, one for the fourth and no start while still locked.
  - The final replay passed both new tests, 38 guard cases, 23 cases combined with T2258 and the Files type check. Changed rows, refusal, cancellation, Stop and Finish all prevented a stale start. The Linux directory pin check remains for Kit.
- 2026-12-28T00:54Z checked: Check changed requests, host refusal, cancellation, Stop and Finish with T2258. Reopening must start nothing.
- 2026-12-28T00:55Z I repeated the final change including the nested timer check. Signed fdb536717 on kit/t2259-transfer-claim, immediately after 48aeb8007.
  - Started Linux trials 52198407335 on arm64 and 52198445651 on x86_64 for the Files types and all three transfer suites.
- 2026-12-28T00:57Z Both Linux trials passed Files types and all 89 checks without skips. Each ran both new queue cases and the native process test.
  - Kit confirmed fdb536717 for its next combined run after 48aeb8007.
- 2026-12-28T00:57Z blocked: Waiting for the combined Kit run and landing after T2258. Both hosted trials passed.
- 2026-12-28T01:33Z The Kit integration now carries a00adb1b7 after T2258. I compared the Files tree and patch with fdb536717 and found no difference. Awaiting the combined checks and main landing.
- 2026-12-28T02:14Z The Files source and test tree in Kit’s combined run 48 at ef933b95a matches 66271a527, including all three transfer changes. Waiting for the workflow results and landing.
- 2026-12-28T02:25Z Kit run 52206645922 at ef933b95a passed the Linux unit jobs on arm64 and x86_64. The combined run and landing remain pending.
- 2026-12-28T02:32Z I read the final verdict for Kit run 52206645922 at ef933b95a. The reference arm64 jobs, Mac and both Linux unit jobs passed. The x86_64 comparison had failures in row menus, first click and launcher timing. The Files tree matches the reviewed changes. Awaiting landing.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-28T03:10Z unblocked
- 2026-12-28T03:10Z I checked the change on main at 497e0468e against fdb536717. The apps/files tree matches at that step.
  - The final tree on main at 3631de379 matches Kit run 52210602832 at 75d4dbf77. I read the successful unit and behavior results on both Linux architectures and the macOS arm64 result.
- 2026-12-28T03:10Z checked: Review the nonvisual change, read the Linux results on both architectures and land with Kit.
- 2026-12-28T03:10Z done

## Result

A copy keeps its place for one 100 ms wait when a busy database prevents its first claim. Files checks the request and asks the host again before starting.

Both Linux architectures passed 89 focused checks and the Files type check. T856 retains the live queue check.
