---
id: T2256
title: Files — Let the pending result reach disk before Finish quits
status: done
owner: apps-transfer-finish
area: apps
created: 2026-12-28
updated: 2026-12-28T00:38Z
parent: T856
---

## Goal

T2250 showed that accepting Quit after Finish could discard the pending result of another completed copy. Reproduce the race on T2249 alone. Try allowing the already scheduled write to complete before asking the host to exit.

Use a private queue change with a recording host and disposable database. Preserve Stop, Cancel Finish and closing from outside. Keep the proposed window and policy unchanged.

## Done when

- [x] Compare a successful and a failed copy against brief and persistent contention. Check Finish, Cancel Finish, Stop and a refused Quit. Show whether an unrelated callback or a second copy can cause an early exit.
- [x] Report the smallest viable correction, a limit on waiting and what survives reopening. Run the relevant queue regressions and count any replay. Keep real desktop shutdown separate.

## Log

- 2026-12-28T00:28Z started: Tracing the Finish exit and deferred result callbacks on T2249 alone with generated copies and SQLite.
- 2026-12-28T00:29Z The pending result is absent from the unfinished count. Finish can clear Kit’s work notice, call quit and retire the timer before another answer attempt. Checking both the notice and the Quit call against the original store.
- 2026-12-28T00:30Z On signed T2249 alone, both a success and a failure were lost when the other copy finished first. Finish cleared the notice, then quit before the timer. Two busy answers lost both.
  - All six original cases reopened without replay. The real store refuses dismissal while a row is still claimed. Checking dismissal of a matching saved answer and reentrant shutdown as well.
- 2026-12-28T00:31Z First comparison passed on the private draft. It holds the existing work notice through the last scheduled result write, then rechecks Finish. Two busy answers, reversed callback order and synchronous nested notifications quit once after the writes.
  - The focused regression failed on the original and passed in the draft. 22 store, 41 queue and 20 reader tests passed, excluding the two filesystem process-exit cases.
- 2026-12-28T00:32Z I reproduced the six early exits on T2249 and replayed all 25 private cases including a 103 ms delayed write. A second refusal left the result uncertain. Stop and external close still canceled the timer. Across 31 reopens no copy ran again. The three focused suites passed 83 cases. The replay excluded the two process exit checks.
- 2026-12-28T00:34Z The first draft could lose a waiting cancellation if an abort listener repeated the external end. A separate marker for the host close now preserves the original behavior. Reentrant dismissal during publication and a matching saved answer before the timer each let Finish complete once.
  - With the same lock across both retries, the notice cleared once after the last refusal and the host got one Quit call. Releasing in time preserved both answers. The ordinary timer took about 102 ms here. Cancel Finish kept the write without quitting. Stop and external close retired it.
- 2026-12-28T00:34Z checked: Compare a successful and a failed copy against brief and persistent contention. Check Finish, Cancel Finish, Stop and a refused Quit. Show whether an unrelated callback or a second copy can cause an early exit.
- 2026-12-28T00:34Z Ready for review in build/t2256 with a guarded replay and patch. Eight original and 27 draft databases reopened without replay. The draft recorded 54 producer starts and 19 Quit calls, including thrown calls. The two additional nested end controls preserved the waiting cancellation.
  - 83 tests passed excluding filesystem process-exit cases. The host and copy answers were generated. No desktop shutdown, screen or policy change.
- 2026-12-28T00:34Z checked: Report the smallest viable correction, a limit on waiting and what survives reopening. Run the relevant queue regressions and count any replay. Keep real desktop shutdown separate.
- 2026-12-28T00:38Z done

## Result

Finish could clear the work notice and quit before a scheduled result save. The trial let the existing callback return first. It kept both answers when the lock cleared in time and never repeated a transfer. A second refusal still leaves uncertainty. T2258 carries the proposed change.
