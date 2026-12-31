---
id: T2191
title: Files — Recover a name conflict after a temporary lock without repeating a transfer
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T21:23Z
parent: T856
---

## Goal

Fix the queue failure in T2190. A temporary writer can prevent the observed name conflict reaching either live reader. The queue then waits for a choice nobody can make.

Advance the saved state only after a matching write. Give the original live job one bounded chance to save the same conflict after a transient lock. A stale callback must never revive a canceled, replaced or retired job. Never retry a file operation or automatically choose a new name. Keep persistent errors as evidence and leave the window and shutdown policy unchanged.

## Done when

- [x] Reproduce the invisible choice with the old queue. Once the lock clears, both readers can resolve the same conflict. Only an explicit Keep Both can start a fresh attempt.
- [x] Check Stop, close, failed writes, unrelated activity, stale attempts and a lock that stays busy. Bound the number of writes and leave no scheduled retry after the owner ends. Verify saved results on reopen.
- [x] Review the focused changes with Apps. Confirm both Linux architectures and the landed source with Kit.

## Log

- 2026-12-27T20:27Z started
- 2026-12-27T20:29Z The queue advances to answered before saving. I will compare the saved attempt, batch and previous conflict directly so that Stop can replace either its claim or its own saved conflict.
  - I will use the two-reader test with an independent database writer and a controlled timer.
- 2026-12-27T20:30Z The new regression failed against 636d68009. After releasing the writer, the other job finished but the affected reader still had no conflict row one second later.
- 2026-12-27T20:31Z The first correction passed the same two-reader regression. It retries only the busy answer, using the current job and saved batch. The second copy started only after Keep Both.
  - The three focused suites passed 69 tests. One native copy check needs Linux. I am adding checks for supersession, repeated refusal and cleanup.
- 2026-12-27T20:31Z checked: Reproduce the invisible choice with the old queue. Once the lock clears, both readers can resolve the same conflict. Only an explicit Keep Both can start a fresh attempt.
- 2026-12-27T20:31Z Stop and close canceled the claim and removed the pending timer. An already collected callback did nothing. A second lock refusal stopped at two writes.
  - Changing the stored batch or saving a different result protected that row, including during close. A reader could cancel a newly saved conflict inside the commit notification.
- 2026-12-27T20:33Z A separate check used the real timer and closed both database connections. Ten reopens preserved the observed completion, cancellation or uncertain claim. None dispatched a producer.
  - Scoped Files types passed. The three focused suites passed 77 tests and skipped the Linux-only native copy check.
- 2026-12-27T20:33Z checked: Check Stop, close, failed writes, unrelated activity, stale attempts and a lock that stays busy. Bound the number of writes and leave no scheduled retry after the owner ends. Verify saved results on reopen.
- 2026-12-27T20:34Z Signed 26284ad2b on kit/t2191-conflict-save for Apps review. No push. The delayed write has one 100 ms timer per busy conflict. A persistent failure remains uncertain.
  - The window and shutdown policy are unchanged. Both Linux checks and landing remain open.
- 2026-12-27T20:35Z Apps reproduced the missing conflict on 636d68009 and reviewed the saved state, cancellation and delayed callback. Replayed all 77 passing checks, scoped types and ten reopens. One native copy test needs Linux.
  - Signed 0624e12c1 has the same tree as 26284ad2b. Pushed kit/t2191-conflict-save for Kit’s next joint run. A second busy write leaves the outcome uncertain. The window and shutdown policy are unchanged.
- 2026-12-27T20:35Z blocked: Waiting for Kit to run both Linux unit jobs and land the reviewed change in the joint group.
- 2026-12-27T20:36Z Kit read 0624e12c1 and accepted it as the first change for joint 45. Both Linux unit jobs are planned.
- 2026-12-27T20:48Z Kit confirmed 0624e12c1 is in the tree for group 45. The completed run 52166184257 covers group 44 only.
- 2026-12-27T21:01Z Kit put the change into joint 45, run 52170767696. The two Linux unit jobs are part of that run. Results and landing are still pending.
- 2026-12-27T21:01Z Confirmed that the entire apps/files tree in 18110657f matches 0624e12c1. This includes the conflict retry and its regression check.
- 2026-12-27T21:21Z On main with 95865a3af (the framework's forty-fifth version). Both Linux unit jobs are in run 52170767696. Apps' coordinator verifies and closes.
- 2026-12-27T21:22Z unblocked
- 2026-12-27T21:22Z I read run 52170767696 at 18110657f. The Linux unit jobs passed in 5m25s on arm64 and 5m47s on x86_64. The macOS job passed too.
  - The Files tree is identical at the reviewed 0624e12c1, the tested head and 95865a3af on main. The change landed as 609d4ebb6.
- 2026-12-27T21:23Z checked: Review the focused changes with Apps. Confirm both Linux architectures and the landed source with Kit.
- 2026-12-27T21:23Z done

## Result

Landed in 609d4ebb6. Both Linux unit suites passed on the same Files sources. After a brief lock, the queue retries the conflict write once and both readers can offer the choice. It never repeats the transfer.
A second refusal can still leave Finish waiting. The running transfer window and shutdown checks remain in T856.
