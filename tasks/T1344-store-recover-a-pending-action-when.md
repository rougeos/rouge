---
id: T1344
title: Store — Recover a pending action when Watch first shows the finished job
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:48Z
parent: T851
---

## Goal

T1341 found that a lost receipt can leave an action unavailable even after a followed jobs list shows completion. The one-time check can see the job while it is active and arrive after the followed list. The active and completed readings can also reach the screen in one turn.

Recover in the affected detail and group controllers. Keep the lost result unconfirmed. A new reading can establish that work has ended without establishing who started it. Keep idle readers quiet.

## Done when

- [ ] Reproduce the failure before changing each controller. Check either reply order and both a direct ending and two readings together. Include multiple readers and unrelated jobs. Preserve deliberate reload and reconnect.
- [ ] Check exact counts of Watch, List, writes and Cancel. Do not retry a write, claim another job, poll or refresh on each heartbeat. Run the Store checks, types and structure, then verify both Linux targets.

## Log

- 2026-12-24T08:44Z started
- 2026-12-24T08:45Z Reproduced all 44 frozen T1341 schedules before editing either controller on 193b23671. A direct end kept detail pending. An older busy reply arriving after the group List kept Update All pending. Testing a scoped recheck on observed completion, including two active detail windows.
- 2026-12-24T08:48Z The candidate renews an uncertain detail request once across its readers on a new end. Update All retires an older busy check before reading back. A change of automatic setting during that check exposed a redundant third List. The controller now keeps the existing read until another group is active.
  - All 118 Store checks passed, including six regressions covering independent detail windows and group readers. Running the reviewed diff again against clean archive controls.
