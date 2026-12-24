---
id: T1375
title: Store — Recheck a staged update when returning to its page
status: in-progress
owner: Store agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:06Z
parent: T851
---

## Goal

T1372 found that returning after the last old copy exits can keep showing a request to restart. The job describes completion. Only the current local inventory says which builds are open.

Recheck the local inventory on a new visit to an app last known to need a restart. Avoid background polling, unnecessary requests and acting on the old reading while the local check is pending. Keep the existing rules for offers and explicit reload.

## Done when

- [x] Reproduce the stale page and cover return with an old copy remaining, last copy gone, unavailable or delayed replies and a changed selection. Measure List, Access and Look calls and preserve ordinary visits and completed job history.
- [ ] Check both Linux targets and compare the reviewed change with main. Record what a page left open still cannot know.

## Log

- 2026-12-24T09:53Z started
- 2026-12-24T09:56Z Reusing the T1372 mounted controller replay. A staged selection needs a List ahead of its Access and any requested offer. I am checking it alongside existing local-only reconciliation, including a completion that arrived while another page was selected.
- 2026-12-24T09:56Z The control reproduced all four staged failures. False and unknown restart flags stayed quiet. The first candidate passed the new checks and removed obsolete Access and Look calls in three existing job tests. I am retaining their stale-reply checks with the earlier Access and checking the new exact call counts.
- 2026-12-24T10:00Z With the original controllers, seven new return cases failed and three controls passed. The candidate passed all 128 Store tests and 24 generated controller scenarios twice with matching traces, plus types and structure.
  - A known restart on return took one List then Access, adding one Look for a deliberate offer. Reconciliation after a completion on another page made no Look. A fast second visit retired the first read, and Reload in the same batch shared one List.
  - A page left open still needs a fresh reading to notice the last old copy exiting. The job retains the restart flag from completion. Both Linux checks remain with the coordinator.
- 2026-12-24T10:00Z checked: Reproduce the stale page and cover return with an old copy remaining, last copy gone, unavailable or delayed replies and a changed selection. Measure List, Access and Look calls and preserve ordinary visits and completed job history.
- 2026-12-24T10:05Z Reproduced seven failing cases out of ten before the change. The patch passed all 128 Store tests, type and controller checks and the 24 recorded cases. Checking what a returning page exposes during the very first layout.
- 2026-12-24T10:06Z The first returning layout still exposed the old page as current. In a controlled mounted reader, invoking the newly published action during that layout sent Remove before the passive effect started List. The existing test pressed only after effects settled.
  - Requested a first-layout test and correction before signing. No actual service or removal was involved.
