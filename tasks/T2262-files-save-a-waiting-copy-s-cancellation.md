---
id: T2262
title: Files — Save a waiting copy’s cancellation without clearing progress
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T03:10Z
parent: T2031
---

## Goal

When a person cancels a waiting copy during a short database lock, keep that cancellation in history. T2260 found that a second attempt to save the answer can work, but must respect progress recorded in the meantime.

Remove the copy from the queue straight away. Never reclaim it, delay Stop or change how Files handles restored requests.

## Done when

- [x] Show two readers and a fresh open with the canceled entry saved. The canceled copy never starts. A neighbor starts once.
- [x] Preserve changed rows including pending progress. Keep Finish, Stop, immediate end and a second refusal bounded. Check a cancellation during the T2259 delay.
- [x] Review the change and the Linux results on both architectures and land with Kit.

## Log

- 2026-12-28T00:56Z started
- 2026-12-28T00:56Z Checking T2260 against signed T2259 and the deferred first claim. Local tests will wait for normal memory pressure.
- 2026-12-28T00:57Z The T2259 wait keeps the same live job at the head. A cancellation must retire that job before trying to save its answer, even if dispatch is due.
  - I will use the existing single answer callback only for an individually canceled waiting copy. A pending row with progress must refuse the write, while an ordinary claimed copy still clears its saved sample on completion.
- 2026-12-28T00:59Z The sparse branch kit/t2262-cancel-save at fdb536717 has three cases for a cancellation halfway through the claim delay. The next copy can take that slot while Finish waits for the last answer.
  - Memory pressure is still at the warning level. The local guard deferred the first checks, so I am preparing the remaining comparison offline.
- 2026-12-28T01:00Z At normal pressure the signed T2259 queue quit early in all three new cases. With the fix both readers and two fresh opens saw the saved cancellation in all six brief lock cases. The waiting copy never started and the next copy started once.
  - The queue-only control erased a pending 4 of 12 byte sample. The guarded update retained it, while the claimed peer finished normally.
- 2026-12-28T01:00Z checked: Show two readers and a fresh open with the canceled entry saved. The canceled copy never starts. A neighbor starts once.
- 2026-12-28T01:00Z A cancellation 50 ms into T2259’s wait let the neighbor start at 100 ms. At 150 ms Finish saw the saved cancellation, changed row or second refusal and quit once. Duplicate deliveries, Stop, immediate end and a move produced no extra write.
  - All 91 local transfer checks, Files types, 38 guard cases and 23 combined cases passed. The Linux process check needs directory pins. The branch is ready for coordinator review.
- 2026-12-28T01:00Z checked: Preserve changed rows including pending progress. Keep Finish, Stop, immediate end and a second refusal bounded. Check a cancellation during the T2259 delay.
- 2026-12-28T01:01Z I reproduced all three early exits on fdb536717. The correction passed Files types and 91 local checks, with one Linux skip. The revised pending update preserved progress in the comparison.
  - I signed 463dbf36c on kit/t2262-cancel-save. Hosted Linux trials 52199045046 and 52199067252 are running.
- 2026-12-28T01:03Z I read the Linux arm64 and x86_64 results. Both passed the Files type check and 92 checks with no skips, including the three new cases. Kit has 463dbf36c to follow T2259.
  - The cancellation remains effective even if a second lock or shutdown prevents the history update.
- 2026-12-28T01:03Z blocked: Waiting for the combined Kit run and landing after T2259. The native disk handoff remains separate in T2031.
- 2026-12-28T01:14Z Kit confirmed the order for the next combined run. T2258, T2259 and T2262 follow the landed T2249.
- 2026-12-28T01:33Z I checked the three integrations in sequence. The last one, 66271a527, matches 463dbf36c across Files including the tests. It remains outside main pending the combined run.
- 2026-12-28T02:14Z The Files source and test tree in Kit’s combined run 48 at ef933b95a matches 66271a527, including all three transfer changes. Waiting for the workflow results and landing.
- 2026-12-28T02:25Z Kit run 52206645922 at ef933b95a passed the Linux unit jobs on arm64 and x86_64. The combined run and landing remain pending.
- 2026-12-28T02:33Z I read the final verdict for Kit run 52206645922 at ef933b95a. The reference arm64 jobs, Mac and both Linux unit jobs passed. The x86_64 comparison had failures in row menus, first click and launcher timing. The Files tree matches the reviewed changes. Awaiting landing.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-28T03:10Z unblocked
- 2026-12-28T03:10Z I checked the change on main at a9276989f against 463dbf36c. The apps/files tree matches at that step.
  - The final tree on main at 3631de379 matches Kit run 52210602832 at 75d4dbf77. I read the successful unit and behavior results on both Linux architectures and the macOS arm64 result.
- 2026-12-28T03:10Z checked: Review the change and the Linux results on both architectures and land with Kit.
- 2026-12-28T03:10Z done

## Result

Canceling a waiting copy removes it immediately. Files can retry saving the cancellation once without clearing newer progress or starting the copy.

Both Linux architectures passed all 92 focused checks and the Files type check. Checking the release of a real external disk selection remains in T2031 and T2283.
