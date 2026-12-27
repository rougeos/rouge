---
id: T2077
title: Files — Check the one-time recovery offer with two saved windows
status: done
owner: apps-crash-recovery
area: apps
created: 2026-12-27
updated: 2026-12-27T14:03Z
parent: T1678
---

## Goal

Model the choice in T1678 (D559) against Files’ saved windows and launch requests. Offer to reopen windows once on a manual launch only after a confirmed Files crash. Keep unknown exits quiet and retain recoverable state.

Use controlled evidence while Kit investigates. Keep this a private check of behavior with no changes to the installed app or its windows.

## Done when

- [x] Exercise confirmed crash, ordinary quit, sign-out, unknown exit, fresh launch after a failed start, forced close, duplicate requests, background launch and a late desktop restore. Check that the offer only names windows lost in the relevant run and never appears twice.
- [x] Show what protects the rows and how to match a run, key and placement. Record any missing Kit input and preserve unrelated records and transfers. Provide an isolated replay.

## Log

- 2026-12-27T13:45Z started: Checking the owner’s one-time offer against generated Files windows. I’ll supply controlled crash and launch evidence while Kit investigates T2075.
- 2026-12-27T13:46Z Files version 7 saves the placement and the lifetime key separately. It has no record of which run showed a window. Kit also allows other callers to send Activate.
  - I’ll use a separate trial record for shown windows and a controlled launch origin. The trial will recheck the saved pair both before the offer and on acceptance.
- 2026-12-27T13:48Z The trial now reserves a single offer per crash in a generated database. A refused write must leave no visible offer, and a later launch with valid evidence can retry.
  - I’m also checking the case where Files stops between committing the reservation and drawing the offer. The first run deferred under host memory pressure.
- 2026-12-27T13:49Z The first replay passed 18 scenarios when memory pressure returned to normal. A fresh process compared all four Files tables in 18 databases, including three transfer states.
  - A committed reservation prevented any repeat after a simulated stop before presentation, at the cost of a missed offer. I’ll check the separate risk of a late desktop request after a failed Close write.
- 2026-12-27T13:49Z checked: Exercise confirmed crash, ordinary quit, sign-out, unknown exit, fresh launch after a failed start, forced close, duplicate requests, background launch and a late desktop restore. Check that the offer only names windows lost in the relevant run and never appears twice.
- 2026-12-27T13:50Z Two replays matched across 20 generated scenarios on Files and Kit 025f0eeee. Only the two shown windows qualified among 47 rows. A late desktop restore and an answer never opened the same browser twice.
  - After a refused Close deletion, the controller stopped but all four Files tables still matched the crash fixture. A separate simulated close record kept that browser out of both paths.
  - A fresh process checked every remaining placement, layout, transfer row and generated document. Run python3 -B build/t2077/replay to repeat the check.
  - Kit T2075 still needs to identify a genuine crash, the exact run and manual intent. The launch, run membership and offer were simulated. No installed app or saved data was touched.
- 2026-12-27T13:50Z checked: Show what protects the rows and how to match a run, key and placement. Record any missing Kit input and preserve unrelated records and transfers. Provide an isolated replay.
- 2026-12-27T13:56Z I reviewed the model and both identical logs. The trial reserves at most one offer per crash before display. Stopping after that reservation can lose the prompt. A failed Close write also requires independent evidence of which windows were still open. Kit T2075 has the findings.
- 2026-12-27T13:57Z Kit T2075 proposes recording each run’s shown placements separately from Files, with Close recorded first. A partial desktop restore needs to leave the remaining lost windows eligible. The proposal has not been implemented.
- 2026-12-27T13:57Z I checked the results for all 20 scenarios from two identical logs. Neither browser opened twice. With Plans already restored, only Reports was offered. Under host memory pressure I checked the recorded results instead of starting a third run.
- 2026-12-27T13:57Z When pressure returned to normal my independent replay matched both logs exactly. All 20 databases reopened correctly. Kit accepted the four interfaces proposed in T2075. Compare them to the trial before integration.
- 2026-12-27T13:58Z Kit T2075 plans currentRun(), crashedRun() with the run and shown window IDs, forgetCrash(run) and activate.isByPress. Check placement reuse and a delayed clear against a newer report.
- 2026-12-27T13:58Z I’ll compare the T2075 names with the existing trial. Kit supplies the previous run and shown placements. Files still has to remember which lifetime key used each one.
- 2026-12-27T13:59Z The second variant uses currentRun(), crashedRun(), forgetCrash(run) and activate.isByPress. The proposed independent list can exclude a closed placement after a refused deletion from the crash offer.
  - An ordinary desktop Restore uses a different route. I’ll check what its lookup can still see. The Mac deferred the first replay for memory pressure.
- 2026-12-27T14:00Z The four proposed Kit calls passed 11 generated scenarios. I used one low priority Node process at a time with a 48 MiB old heap and 1 MiB semi-space at warning pressure.
  - Kit excluded a failed Close in the original run. After a partial restore, Files also needed the new run written against the restored key before another refused Close. Only Reports was offered in each case.
  - A delayed forgetCrash for the first run preserved the next crash report. Placement lookup by itself could still find the closed row. Independent desktop restores need their own close guard.
- 2026-12-27T14:01Z Two further runs matched exactly. Use python3 -B build/t2077/replay --kit for the 11 new cases. The default replay keeps the original 20.
  - The additional checks use simulated Kit calls and actual Files controllers with SQLite. Host reporting, launch delivery and the installed app still need verification after T2075 lands.
- 2026-12-27T14:02Z My replay against the four simulated Kit calls reproduced all 11 cases. A delayed clear preserved the newer report. On a partial restore, record the current run against the original key and placement. Check the separate desktop Restore path against a refused Close.
- 2026-12-27T14:03Z done

## Result

The original 20 checks and 11 with the proposed Kit calls passed with generated data. My replays reproduced both. The trial uses the real Files window controllers and SQLite. See 516c714cb.

A separate record of open windows excludes a closed window whose deletion failed. Record the new run on a partial restore. Check the independent desktop Restore path too. T1678 still needs real Kit T2075 evidence and an installed check.
