---
id: T2247
title: Files — Preserve a completed transfer beside a conflicting copy
status: in-progress
owner: apps-transfer-answer
area: apps
created: 2026-12-27
updated: 2026-12-27T23:50Z
parent: T856
---

## Goal

T2187 tried one job at a time. Files can run two. See whether a successful copy or a failure can disappear during the brief database lock that T2191 already handles for a name conflict. Prepare the smallest private code change if it can.

Keep file dispatch, the visible choices and the current shutdown policy intact. Never repeat work to recover its result.

## Done when

- [x] Use the actual queue, generated files or recording producers and two saved readers. Compare both completion orders and a deliberately busy result write with one live conflict. Record what each reader sees, how often the producer ran and what survives reopening.
- [ ] Prepare a minimal private controller patch if the result is lost. Check a second refusal, a superseded answer, a closed queue and a changed job. Allow at most one extra save per live result. Explain what is safe under current ownership and what still needs the window or shutdown decision.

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
