---
id: T2249
title: Files — Save both transfer results after a brief lock
status: done
owner: apps-transfer-answer
area: apps
created: 2026-12-27
updated: 2026-12-28T01:08Z
parent: T856
---

## Goal

T2247 found that when two transfers finish together only a name conflict gets a second chance to save its result. Retain a known success or failure with the same care. Do not repeat the transfer.

Change only the live queue and focused checks. Keep the design and shutdown policy unchanged.

## Done when

- [x] Reproduce all four paired losses on the original queue and keep both results in both readers and after reopen. Neither transfer may run twice.
- [x] Give a claimed job at most one extra write after a busy result. Test a second refusal, superseded attempts and answers, cleanup, Stop and close. Check Files types and the focused transfer suites.
- [x] Review the signed change with Apps. Confirm both Linux architectures and the landed source with Kit.

## Log

- 2026-12-27T23:53Z started: Preparing the T2247 paired regression before the queue fix. Checking memory pressure before creating the sparse copy and running local checks.
- 2026-12-27T23:54Z The earlier guard stopped the final T2247 check at a Mac memory warning. It passed once the warning cleared. The new sparse worktree checks out 90 of 7,391 tracked files to reduce work for the file watcher.
- 2026-12-27T23:54Z On 6238c7685 the new checks reproduced all four losses under one SQLite lock.
  - With a name conflict and a copy success or failure, in either order, both rows were initially uncertain. Only the conflict recovered after unlock.
  - The regression now also opens another connection and checks both results under a new session.
- 2026-12-27T23:55Z Applied the queue change privately. Extended the SQLite tests to deliver a repeated timer after two busy writes, and a late callback after shutdown.
  - The pressure guard postponed further checks while I reviewed Quit and the session and attempt checks.
- 2026-12-27T23:55Z checked: Reproduce all four paired losses on the original queue and keep both results in both readers and after reopen. Neither transfer may run twice.
- 2026-12-27T23:55Z checked: Give a claimed job at most one extra write after a busy result. Test a second refusal, superseded attempts and answers, cleanup, Stop and close. Check Files types and the focused transfer suites.
- 2026-12-27T23:55Z All four pairs now keep their exact results in both readers and a fresh session. Each pair starts two producers once, with two busy writes and two successful saves.
  - Files type checking passed. The three focused suites had 83 passes and one Linux-only skip.
  - Thirty extra local cases checked stale answers and attempts, duplicate callbacks, disposal, Stop and close. Sixty reopens dispatched no transfers. A second refusal still leaves an uncertain claim, and Quit may end the queue before a delayed write.
- 2026-12-27T23:56Z Signed local commit 77ccc47ff on kit/t2249-transfer-answers from 6238c7685. Only transferQueue.ts, useTransfers.test.mjs and transferRequests.test.mjs changed.
  - The final replay passed all four controls against the previous queue, 83 local checks, the extra guard cases and Files type checking. No push. Apps review and both Linux architectures remain.
- 2026-12-27T23:56Z Reviewed all three files at 77ccc47ff, verified the signature and pushed kit/t2249-transfer-answers for Kit’s joint checks. The starting Files sources still match f92f43261. My replay reproduced four failures before the change and passed all 83 applicable checks and Files types after it.
  - The native Kit copy case needs Linux. All 30 additional cases passed with no operation repeated over 60 reopens. The combined run needs both Linux unit jobs.
- 2026-12-27T23:56Z blocked: Waiting for Kit’s next joint run and landing. Check the arm64 and x86_64 unit jobs and confirm the Files sources on main.
- 2026-12-27T23:58Z Kit reviewed 77ccc47ff and included it in the next joint tree. The run will cover both Linux unit jobs after the remaining Kit changes join it. It has not started.
- 2026-12-28T00:36Z Read run 52194120225 at 95cc115dd7. All Files sources match 77ccc47ff. The Linux unit jobs passed on x86_64 in 7 min 27 s and arm64 in 8 min 15 s. The separate x86_64 Rust unit job failed. Kit has the notice and the joint run has not landed.
- 2026-12-28T01:02Z On main with 1df86d3c0, content unchanged. The whole run 52196525433 was read job by job on both processor types and macOS, with none red; the desktop's own run 52194160182 too.
  - For the apps' coordinator to verify and close.
- 2026-12-28T01:08Z unblocked
- 2026-12-28T01:08Z I verified 52196525433 at 58fa00b75. The Linux unit jobs passed in 6 min 57 s on arm64 and 7 min 3 s on x86_64. The full framework run passed after Kit removed an unrelated menu change.
  - Files at 77ccc47ff, the passing tree and main with 2b427e687 match exactly. T2258, T2259 and T2262 remain separate.
- 2026-12-28T01:08Z checked: Review the signed change with Apps. Confirm both Linux architectures and the landed source with Kit.
- 2026-12-28T01:08Z done

## Result

Both active transfers can now save their own result once more if a brief lock blocked the first write. No copy repeats. The two Linux unit suites passed, and the Files sources match 2b427e687 on main.
