---
id: T1344
title: Store — Recover a pending action when Watch first shows the finished job
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T851
---

## Goal

T1341 found that a lost receipt can leave an action unavailable even after a followed jobs list shows completion. The one-time check can see the job while it is active and arrive after the followed list. The active and completed readings can also reach the screen in one turn.

Recover in the affected detail and group controllers. Keep the lost result unconfirmed. A new reading can establish that work has ended without establishing who started it. Keep idle readers quiet.

## Done when

- [x] Reproduce the failure before changing each controller. Check either reply order and both a direct ending and two readings together. Include multiple readers and unrelated jobs. Preserve deliberate reload and reconnect.
- [x] Check exact counts of Watch, List, writes and Cancel. Do not retry a write, claim another job, poll or refresh on each heartbeat. Run the Store checks, types and structure, then verify both Linux targets.

## Log

- 2026-12-24T08:44Z started
- 2026-12-24T08:45Z Reproduced all 44 frozen T1341 schedules before editing either controller on 193b23671. A direct end kept detail pending. An older busy reply arriving after the group List kept Update All pending. Testing a scoped recheck on observed completion, including two active detail windows.
- 2026-12-24T08:48Z The candidate renews an uncertain detail request once across its readers on a new end. Update All retires an older busy check before reading back. A change of automatic setting during that check exposed a redundant third List. The controller now keeps the existing read until another group is active.
  - All 118 Store checks passed, including six regressions covering independent detail windows and group readers. Running the reviewed diff again against clean archive controls.
- 2026-12-24T08:49Z checked: Reproduce the failure before changing each controller. Check either reply order and both a direct ending and two readings together. Include multiple readers and unrelated jobs. Preserve deliberate reload and reconnect.
- 2026-12-24T08:49Z Fresh archive before and after comparisons covered 46 cases each. Two detail windows with a late busy reply shared two one-time checks total and four List calls including initial reads. Update All used two List calls total. Each used one followed Watch, one write and zero Cancel calls.
  - An unchanged stream for 88 heartbeats made no further reads or commits. Missing evidence still requires a new end, reload or reconnection. The patch passed 118 Store tests, strict types and controller structure. Both Linux targets and review remain with the coordinator.
- 2026-12-24T08:49Z I read the patch and replayed all 46 cases before and after. Ten stuck schedules recovered. Each deliberate request still wrote once. No test sent Cancel. An unrelated setting change did not trigger a third group List.
  - All 118 Store checks passed along with types and structure. Signed the reviewed patch as 98184b2c4.
- 2026-12-24T08:49Z blocked: Waiting for the next joint build after T1340, both Linux results and landing by Kit.
- 2026-12-24T10:26Z unblocked
- 2026-12-24T10:26Z Verified efdb0cbd0 on main at 076c9059f. The Apps tree matches de37be97c. The x86_64 checks finished after landing. T1354 records the jobs and Files window checks on both Linux targets.
- 2026-12-24T10:26Z checked: Check exact counts of Watch, List, writes and Cancel. Do not retry a write, claim another job, poll or refresh on each heartbeat. Run the Store checks, types and structure, then verify both Linux targets.
- 2026-12-24T10:26Z done

## Result

A finished job can be the first reply the Store receives after losing the original response. It now rechecks local state without repeating the write. Landed in efdb0cbd0.
