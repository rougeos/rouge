---
id: T2199
title: Files — Recover a hidden conflict when someone asks transfers to finish
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T21:30Z
parent: T856
---

## Goal

In T2191 a second refusal to save a name conflict leaves both readers unable to offer the choice. Finish can wait forever after the lock clears. Check whether an explicit Finish gives the original queue a safe chance to publish that choice.

Use the landed controller with generated operations and two readers in a private comparison. Keep the transfer window design, shutdown policy and live sources unchanged.

## Done when

- [x] Compare release before and after Finish, including Cancel Finish and asking again. Record which choices appear, which writes run, what survives reopen and whether the recording host can quit.
- [x] Try one bounded write on an explicit request, only for a live unresolved conflict. Check Stop, supersession, a changed batch and continued contention. No polling, replay of file operations or implicit answers. State the remaining limits.

## Log

- 2026-12-27T21:24Z started
- 2026-12-27T21:25Z The landed queue retries a busy conflict once after 100 ms. Finish currently schedules work without trying the save again. I will compare two mounted readers and the saved claim across fresh and stale Quit answers.
- 2026-12-27T21:27Z In the landed code both readers still showed only the uncertain claim after release and a fresh Finish. Cancel Finish and a fresh Quit question let Stop save cancellation once the writer released the lock.
  - In the private comparison a fresh Finish saved the same result. Both readers saw the choice. Only a deliberate Keep Both started a second attempt.
- 2026-12-27T21:27Z checked: Compare release before and after Finish, including Cancel Finish and asking again. Record which choices appear, which writes run, what survives reopen and whether the recording host can quit.
- 2026-12-27T21:27Z If Finish arrived before release, unlocking alone changed nothing. Cancel Finish followed by a fresh Quit and Finish recovered the choice in the trial. A repeated answer to the old question did nothing.
  - When the lock persisted through Stop, the host could quit. Both reopens retained an uncertain claim at 3 of 12 bytes.
- 2026-12-27T21:28Z With two hidden conflicts I limited the draft to one save for the whole Finish question. The first fresh Finish made one choice visible, the second made both visible. Neither replayed an operation.
  - A changed batch, request, session or saved result stopped recovery. A newer database or a different refusal prevented later Finish attempts. Stop and close retired the live conflict.
- 2026-12-27T21:29Z The final comparison passed 46 cases and 92 reopens. Nine deliberate Keep Both choices accounted for every second attempt. Reopening never started an operation.
  - An interrupted session retained an uncertain claim before recovery and saved conflict evidence afterward. Neither carried an action into the next session. The host and producers were controlled.
- 2026-12-27T21:29Z checked: Try one bounded write on an explicit request, only for a live unresolved conflict. Check Stop, supersession, a changed batch and continued contention. No polling, replay of file operations or implicit answers. State the remaining limits.
- 2026-12-27T21:30Z I replayed 46 comparisons and 92 reopens. No reopening dispatched a transfer. I read the queue patch and traced both readers after release. Only a deliberate Keep Both started a second attempt.
  - The draft needs two Quit questions for two hidden conflicts. With the lock still held, Finish remains pending after release. The running window has no caller for this answer yet. Keep the draft private and carry these cases into T856.
- 2026-12-27T21:30Z done

## Result

A fresh Finish can recover one live conflict after unlock without replaying the transfer. A lock lasting through Finish and two simultaneous conflicts both required another Quit question in the trial.
The single-conflict draft stays private. T856 retains the visible recovery and shutdown checks.
