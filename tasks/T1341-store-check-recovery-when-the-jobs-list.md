---
id: T1341
title: Store — Check recovery when the jobs list stays unchanged
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:44Z
parent: T851
---

## Goal

T1340 saw an action stay pending through 61 identical empty readings after a conflicting one-time check. The OS holds a finished job for ten minutes and a followed Watch normally reports each change. Reconcile what a real caller can observe with the scripted case before changing code.

Use a generated recipient on the actual Store session and Kit methods. Keep busy or unknown evidence distinct from a confirmed outcome. A lost reply must never authorize Cancel or repeat a request.

## Done when

- [x] Check the order of updates, expiry, disconnect and reconnect, deliberate reload, dropping a reader and a stalled reader. Distinguish which schedules are possible under the current service contract and reproduce any reachable failure.
- [x] Measure recovery, job requests and reads for the detail and group actions. Preserve the quiet session without extra refreshes or redraws. Record whether a targeted repair is required and which part owns it.

## Log

- 2026-12-24T08:40Z started
- 2026-12-24T08:41Z The service publishes the full list on change and repeats it after seven seconds. It samples under a lock, so a job can go straight from unseen to finished for a followed reader. Finished jobs are kept for ten minutes.
  - A healthy followed connection cannot report ten minutes of only empty lists while the same service retains that job. I will compare an active one-shot check followed directly by completion with delivery in two reads and in one buffered message.
- 2026-12-24T08:43Z Confirmed a reachable missed recovery with generated input on 193b23671. The start reply is lost. A one-time Watch sees the active job. The followed Watch then shows its end directly, or both rows reach Kit in one read. The app detail stays pending through ten minutes of retained completion and expiry.
  - Update All usually recovers on that first end. If the older busy reply arrives after the end and the local List it triggered, the group can stay pending too. Both recover when the active and ended rows reach separate renders.
- 2026-12-24T08:44Z 44 cases replayed twice with identical results using 193b23671. Direct completion and packed active plus terminal frames retained the detail lock with only one List and one fresh Watch. The group stuck with two Lists and one check when the older busy response arrived after List.
  - Separate visible steps recovered with two Lists and two one-time checks for both actions. Reconnection recovered. Deliberate Reload added two Lists and one check. A quiet session added zero requests or commits over 88 heartbeats.
  - Each active case sent one write and zero Cancel calls. The narrow repair is to renew verification on a new relevant end in Store, preserving uncertainty. The Apps coordinator has the bounded replay for T1344.
- 2026-12-24T08:44Z checked: Check the order of updates, expiry, disconnect and reconnect, deliberate reload, dropping a reader and a stalled reader. Distinguish which schedules are possible under the current service contract and reproduce any reachable failure.
- 2026-12-24T08:44Z checked: Measure recovery, job requests and reads for the detail and group actions. Preserve the quiet session without extra refreshes or redraws. Record whether a targeted repair is required and which part owns it.
- 2026-12-24T08:44Z I read the service and controller code and repeated all 44 cases from 193b23671. The results matched both recorded runs.
  - The service sends the current list. A followed client can miss an active step. Ten minutes of empty answers while a job is retained is a control. T1344 takes the reachable case.
- 2026-12-24T08:44Z done

## Result

A missed active step left the app action unavailable after completion. A late reply could do the same to Update All. Reload recovered both. Each action sent one write and no Cancel. These measurements use scripted connections.
