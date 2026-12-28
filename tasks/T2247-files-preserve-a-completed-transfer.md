---
id: T2247
title: Files — Preserve a completed transfer beside a conflicting copy
status: done
owner: apps-transfer-answer
area: apps
created: 2026-12-27
updated: 2026-12-27T23:52Z
parent: T856
---

## Goal

T2187 tried one job at a time. Files can run two. See whether a successful copy or a failure can disappear during the brief database lock that T2191 already handles for a name conflict. Prepare the smallest private code change if it can.

Keep file dispatch, the visible choices and the current shutdown policy intact. Never repeat work to recover its result.

## Done when

- [x] Use the actual queue, generated files or recording producers and two saved readers. Compare both completion orders and a deliberately busy result write with one live conflict. Record what each reader sees, how often the producer ran and what survives reopening.
- [x] Prepare a minimal private controller patch if the result is lost. Check a second refusal, a superseded answer, a closed queue and a changed job. Allow at most one extra save per live result. Explain what is safe under current ownership and what still needs the window or shutdown decision.

## Log

- 2026-12-27T23:43Z started: Comparing the live queue at 32d789649 with the T2191 guard. Testing two generated jobs in both orders and reading the saved answers through two connections.
- 2026-12-27T23:44Z In the existing two-reader check, the writer unlocks before the other copy finishes. If both jobs finish under the lock, only the conflict qualifies for the delayed save.
  - I will keep the writer on both answers and read each from the same two live subscriptions. The saved answer already checks the session, batch, exact request and prior state.
- 2026-12-27T23:45Z All four new assertions failed on 32d789649 as expected. Both readers reported two uncertain records during the write lock. Only the conflict returned after unlock in the live readings.
  - I will compare closed and reopened databases, then extend the same guarded write to a claimed terminal result. No change to dispatch or Quit.
- 2026-12-27T23:46Z All four regressions passed with the private guard in both completion orders. Each job started once. Each first write was busy and each of the two live jobs saved its own result once after unlock.
  - I am checking retirement and supersession, pending work, Stop and close, and reopening after the live owner goes away.
- 2026-12-27T23:48Z checked: Use the actual queue, generated files or recording producers and two saved readers. Compare both completion orders and a deliberately busy result write with one live conflict. Record what each reader sees, how often the producer ran and what survives reopening.
- 2026-12-27T23:48Z The original queue saved only the conflict in all four paired runs. Both live readers and eight reopens kept the other claim uncertain. The candidate saved both after release, with zero replay on reopening.
  - The 28 candidate cases passed, including changed batch, session, attempt, state, target and answer. A third request already waiting for a slot can miss its initial claim during this same lock. It remains unstarted. I am measuring the actual Files writer timeout separately.
- 2026-12-27T23:49Z The real Files opener reported a zero millisecond busy timeout with no override. I kept the writer locked through the actual timer. Both terminal attempts returned busy, with about 102 ms between the end of one call and the start of the next.
  - The one second writer wait belongs to the separate small state opener. Files uses the ordinary database.
- 2026-12-27T23:50Z I reproduced all four losses and repeated the private change across 28 cases and 56 reopens without a repeated transfer. The two busy calls took 0.023 and 0.072 ms. The timer left 102 ms between calls with the default Files connection.
  - A third job that cannot make its first claim needs separate treatment. Saving an existing answer never starts it.
- 2026-12-27T23:51Z The final patch passed the four new tests and 12 earlier checks. Thirty generated cases covered retirement, overlapping work, Stop, refusal, replacement and two fresh sessions per case. No transfer replayed across 60 reopens.
  - All seven changed or deleted rows resisted the delayed answer. An injected row with every identity field copied matched. Safety assumes one live owner. Reader disposal leaves that owner active, and successful Quit can still beat the delayed write. No shutdown policy changed.
- 2026-12-27T23:51Z checked: Prepare a minimal private controller patch if the result is lost. Check a second refusal, a superseded answer, a closed queue and a changed job. Allow at most one extra save per live result. Explain what is safe under current ownership and what still needs the window or shutdown decision.
- 2026-12-27T23:51Z Private patch, guarded replay and evidence ready for Apps review. The running window, actual shutdown and admission during a lock remain separate.
- 2026-12-27T23:52Z My final comparison passed four new checks and all 30 generated cases with zero repeat operations in 60 reopens. The pressure guard deferred the final earlier tests. I will repeat those with normal memory. T2249 covers integration and T2250 checks the waiting job.
- 2026-12-27T23:52Z After memory pressure returned to normal the complete replay passed. Both jobs kept their own answers in both readers and the recorded producers ran only once each. The 30 generated cases had no repeat operation across 60 reopens.
  - A successful Quit can still precede the retry. Identical replacement rows cannot be distinguished. Keep one live owner and do not restart operations from saved rows.
- 2026-12-27T23:52Z done

## Result

Confirmed four lost answers and checked the bounded retry on a disposable database. T2249 takes the change through integration. T2250 investigates the separate missed claim. Real shutdown and the transfer window stay with T856.
