---
id: T2258
title: Files — Preserve completed copy results when quitting with Finish
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T03:10Z
parent: T856
---

## Goal

When a person chooses Finish before quitting, wait for the result saves that Files already scheduled for completed transfers. A brief database lock should not erase the answer. Carry the T2256 correction on top of T2249.

Stay within the current retry limit. Do not retry the transfer, wait on a new timer or change the behavior of Stop, external shutdown or the transfer window.

## Done when

- [x] Cover the early Quit on the original queue and the corrected case with two outstanding answers, a second refusal and a change of mind. Keep the host informed until the last scheduled write returns.
- [x] Check the Files types and targeted queue and store suites, then review the branch with Kit for both Linux architectures. Confirm the files on main after landing.

## Log

- 2026-12-28T00:34Z started: Preparing the reviewed T2256 queue correction against the signed T2249 revision with focused SQLite checks for Finish, a sustained lock and Cancel Finish.
- 2026-12-28T00:34Z Pressure rose before checkout. Deferring the sparse worktree and local runs while preparing the test cases privately.
- 2026-12-28T00:36Z Prepared the two additional cases with the existing blocked-answer fixture. They check one quit after the second write refusal and no quit when Finish is canceled while its result still needs saving. The guarded replay will run all three against the original queue first.
- 2026-12-28T00:36Z Kit confirmed that the current joint run already includes T2249. The Finish correction can follow in the next combined run after local review.
- 2026-12-28T00:38Z The Mac has stayed above normal pressure for over three minutes. No checkout or checks started. Preparing the full review diff privately while the guard waits.
- 2026-12-28T00:38Z The coordinator cleared the sparse edit while pressure is elevated. The local branch kit/t2258-transfer-finish starts on signed 77ccc47ff. Only transferQueue.ts and transferRequests.test.mjs changed. The diff check passed.
  - Pressure remains elevated. The type check, three suites and private replay still require normal pressure here. Sent the edited files for coordinator review and a possible hosted check.
- 2026-12-28T00:39Z I reviewed the two-file change. It retains the pending work notice while a scheduled save or a notification is still running. A second refusal ends the wait. Signed 48aeb8007 on kit/t2258-transfer-finish and verified its signature.
  - The Mac has remained at warning pressure. Started the focused Files type check and three transfer suites on hosted Linux arm64 run 52196497598 with the matching module from 52185687636.
- 2026-12-28T00:39Z blocked: Waiting for the focused Linux results on 48aeb8007. Confirm the change with Kit for the next combined run.
- 2026-12-28T00:40Z The signed queue change on 48aeb8007 matches the locally exercised T2256 queue patch exactly. The Mac remains at warning pressure. No new local test or type results claimed. The coordinator owns the Linux checks.
- 2026-12-28T00:41Z unblocked
- 2026-12-28T00:41Z I read the arm64 output of 52196497598. Preparation took 36 seconds and the command two seconds. The final report identified 52173373899 as the native module source, different from the initial estimate. All 87 tests and Files types passed, including the native copy and controlled publication exit cases.
  - Once memory pressure returned to normal, I reproduced the three regressions on 77ccc47ff and verified the signed correction locally. 86 tests passed and the native Linux copy skipped. Files types passed. All 27 further cases reopened without replay. The host was simulated. This does not exercise real desktop shutdown.
- 2026-12-28T00:41Z checked: Cover the early Quit on the original queue and the corrected case with two outstanding answers, a second refusal and a change of mind. Keep the host informed until the last scheduled write returns.
- 2026-12-28T00:41Z blocked: Sent 48aeb8007 to Kit for the next combined run after T2249. Read the Linux unit jobs on both architectures and compare the Files sources on main when it lands.
- 2026-12-28T00:42Z Started the same short trial on x86_64 at 48aeb8007, run 52196801677. This checks the Files behavior independently while the next combined run is being assembled.
- 2026-12-28T00:43Z Linux x86_64 run 52196801677 passed the same 87 checks without skips and passed the Files type check. Preparation took 30 seconds and the command two seconds. Both architectures covered the native copy process exit. The proposed change still awaits the full joint run and landing.
- 2026-12-28T00:53Z Kit confirmed 48aeb8007 for the next combined run after T2249. A separate menus failure caused the previous combined run to restart.
- 2026-12-28T01:33Z Compared 59421990e in Kit’s next integration with the reviewed 48aeb8007. The Files tree and patch match. The combined checks and main landing remain open.
- 2026-12-28T02:14Z The Files source and test tree in Kit’s combined run 48 at ef933b95a matches 66271a527, including all three transfer changes. Waiting for the workflow results and landing.
- 2026-12-28T02:25Z Kit run 52206645922 at ef933b95a passed the Linux unit jobs on arm64 and x86_64. The combined run and landing remain pending.
- 2026-12-28T02:32Z I read the final verdict for Kit run 52206645922 at ef933b95a. The reference arm64 jobs, Mac and both Linux unit jobs passed. The x86_64 comparison had failures in row menus, first click and launcher timing. The Files tree matches the reviewed changes. Awaiting landing.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-28T03:10Z unblocked
- 2026-12-28T03:10Z I checked the change on main at 32df31c7e against 48aeb8007. The apps/files tree matches at that step.
  - The final tree on main at 3631de379 matches Kit run 52210602832 at 75d4dbf77. I read the successful unit and behavior results on both Linux architectures and the macOS arm64 result.
- 2026-12-28T03:10Z checked: Check the Files types and targeted queue and store suites, then review the branch with Kit for both Linux architectures. Confirm the files on main after landing.
- 2026-12-28T03:10Z done

## Result

Files now waits for scheduled transfer results before quitting with Finish. A second refusal ends the wait. The transfer never runs again to save an answer.

Both Linux architectures passed all 87 focused checks and the Files type check. T856 keeps the installed quit and external session checks.
