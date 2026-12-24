---
id: T1341
title: Store — Check recovery when the jobs list stays unchanged
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:41Z
parent: T851
---

## Goal

T1340 saw an action stay pending through 61 identical empty readings after a conflicting one-time check. The OS holds a finished job for ten minutes and a followed Watch normally reports each change. Reconcile what a real caller can observe with the scripted case before changing code.

Use a generated recipient on the actual Store session and Kit methods. Keep busy or unknown evidence distinct from a confirmed outcome. A lost reply must never authorize Cancel or repeat a request.

## Done when

- [ ] Check the order of updates, expiry, disconnect and reconnect, deliberate reload, dropping a reader and a stalled reader. Distinguish which schedules are possible under the current service contract and reproduce any reachable failure.
- [ ] Measure recovery, job requests and reads for the detail and group actions. Preserve the quiet session without extra refreshes or redraws. Record whether a targeted repair is required and which part owns it.

## Log

- 2026-12-24T08:40Z started
- 2026-12-24T08:41Z The service publishes the full list on change and repeats it after seven seconds. It samples under a lock, so a job can go straight from unseen to finished for a followed reader. Finished jobs are kept for ten minutes.
  - A healthy followed connection cannot report ten minutes of only empty lists while the same service retains that job. I will compare an active one-shot check followed directly by completion with delivery in two reads and in one buffered message.
