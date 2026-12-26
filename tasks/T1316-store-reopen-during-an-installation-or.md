---
id: T1316
title: Store — Reopen during an installation or after a missed result
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:41Z
parent: T851
---

## Goal

An installation can outlive the Store process. Recreate the controllers without carrying over any old request or subscription. Compare what a person can see or do when the first job list and the local inventory arrive in either order.

Use generated state and the reviewed Kit and Store code. Check a running job, a missed result, a job that expired, and a new offer for the same app. Keep the existing rule that only an acknowledged job may be cancelled. Do not decide on persistent receipts or change any live service or design.

## Done when

- [x] Trace initial and later calls, including whether a stale offer can send a second request or obscure the current installation. Include a failed or dropped first reply, a second source and a stale callback from the prior process.
- [x] Check that no request is resumed by guessing from the app ID or source. Report the limits on recovery and distinguish any code fault from decisions needed for the user experience.

## Log

- 2026-12-24T07:35Z started
- 2026-12-24T07:36Z The Store action owner starts with an empty request map. Watch rows prove a job exists but cannot restore acknowledgement. Testing both initial reply orders and a Watch failure before its first value, when the old job can finish and expire before the first successful connection.
- 2026-12-24T07:38Z Ordinary reopenings in either order read the current installation and never enabled Cancel by matching ID. Late replies and presses from the retired instance sent nothing. A first Watch timeout with a retained completion reconciled on reconnect.
  - When the initial Watch received Busy past job retention, the first empty answer at 631 seconds made a stale offer usable. A deliberate press sent Install. AlreadyInstalled left the stale offer enabled. A prior successful Watch or a local reread on recovery avoided that request.
- 2026-12-24T07:39Z I repeated the delayed first reading with the signed Store and proposed Kit code. At 631 seconds a press sent Install despite the finished installation. Even after AlreadyInstalled, the offer stayed enabled until a local reread. T1318 tracks the fix.
- 2026-12-24T07:39Z The same stale offer appeared one second after the first Watch dropped when an empty replacement service followed an already completed job. OS persists active jobs only. With a controlled first-retry callback calling the existing local reread, both delays recovered through List and Access without another Install or Look. A healthy connection incurred no extra request. No Store or Kit files changed.
- 2026-12-24T07:40Z checked: Trace initial and later calls, including whether a stale offer can send a second request or obscure the current installation. Include a failed or dropped first reply, a second source and a stale callback from the prior process.
- 2026-12-24T07:40Z checked: Check that no request is resumed by guessing from the app ID or source. Report the limits on recovery and distinguish any code fault from decisions needed for the user experience.
- 2026-12-24T07:40Z Both 19-case runs in build/t1316 matched. Five callback probes during retirement sent no requests. Only an acknowledged new job could be cancelled. A running job stayed visible on its matching page without recovering a request.
  - A separate first-retry callback duplicated List when the answer retained a completion. T1318 should combine both reasons in the existing local refresh and handle AlreadyInstalled. No decision about retaining receipts or presenting old requests. Actual process and service timing still need an installed trial.
- 2026-12-24T07:40Z blocked: Awaiting Apps coordinator review of the controlled restart comparison. T1318 follows up on the stale inventory.
- 2026-12-24T07:41Z I repeated all 19 cases. The traces matched. The service saves only active jobs, so one second after restart is enough to see the same stale action. A standalone extra read duplicated List with a retained completion. T1318 will check that the two reasons for refreshing share one call.
- 2026-12-24T07:41Z done

## Result

Reopening never gave a new process the right to cancel from a matching app alone. A missed first job reading let an obsolete Install offer survive both the restart and the service refusal. T1318 carries the correction. Real process timing still needs an installed check.
