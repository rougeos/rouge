---
id: T1375
title: Store — Recheck a staged update when returning to its page
status: done
owner: Store agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T851
---

## Goal

T1372 found that returning after the last old copy exits can keep showing a request to restart. The job describes completion. Only the current local inventory says which builds are open.

Recheck the local inventory on a new visit to an app last known to need a restart. Avoid background polling, unnecessary requests and acting on the old reading while the local check is pending. Keep the existing rules for offers and explicit reload.

## Done when

- [x] Reproduce the stale page and cover return with an old copy remaining, last copy gone, unavailable or delayed replies and a changed selection. Measure List, Access and Look calls and preserve ordinary visits and completed job history.
- [x] Check both Linux targets and compare the reviewed change with main. Record what a page left open still cannot know.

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
- 2026-12-24T10:07Z The coordinator reproduced a stale action inside the first returning layout. The earlier test called the first retained handler only after the effects ran. I am adding a check in layout and moving the protection earlier while preserving the previous replay separately.
- 2026-12-24T10:08Z A new layout control reproduced Remove followed by List on the first patch. The revision now withholds the page on the first returning render. A child invoked the earlier action and the parent attempted the fresh one during layout. Together they sent only List. All 129 Store tests and 24 replay cases passed once. Checking for unnecessary renders and reads before handoff.
- 2026-12-24T10:10Z The original first-layout control now records loading, no page, no Remove and no call. The revised regression also tries the earlier action from a child layout. It reproduced Remove then List on the first patch, and only List on the second.
  - Run bash build/t1375b/replay. Both runs passed all 129 Store tests and 24 replay cases, types and controller structure. The recorded calls matched. A deferred completion and a staged return still share one local read without a Look. Linux and integration remain with the coordinator.
- 2026-12-24T10:11Z Replayed both the parent and child layout regression. The first candidate sent Remove and List. The replacement showed loading with no page or action and sent only List. The independent original parent check made no write. All 129 Store tests, types, structure and the 24 recorded cases passed.
  - Checking the combined Linux tree next. T1382 follows what these local checks cost for the catalog.
- 2026-12-24T10:14Z The first joint Linux attempt spent all 145 seconds waiting for a slot. Requeued with the latest Files patch and a longer deadline while Mac checks and the catalog review proceed.
- 2026-12-24T10:19Z Signed 83c171e12 from 1bd7fb761 and gave it to Kit. The revised local Linux arm64 run waited 171 seconds for a slot. With T1381 it passed types, controller checks and 670 tests with one skip. The 24 staged scenarios matched.
  - Rechecked 46 shared action cases. All requests, outcomes and listener counts matched. The change cost one or two extra layout commits in some readers. The job and cancel display counts also shifted with those commits. No lost reply acquired cancellation rights.
- 2026-12-24T10:19Z blocked: Waiting for the next Kit build after 1bd7fb761, both hosted Linux checks and comparison with main.
- 2026-12-24T10:32Z The T1388 installation comparison also kept six List calls, two Look calls and four Access calls on both successful orders. The restart correction added no requests during this cycle.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:36Z Replayed T1443 on 9c03aea91. The first return requested List and Access, cleared Restart, and kept it clear when the new version launched. The completed job still correctly described the old process at update time.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 83c171e12 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Check both Linux targets and compare the reviewed change with main. Record what a page left open still cannot know.
- 2026-12-24T12:37Z done

## Result

The Store checks for an old running copy when a person returns to a staged update. A page left open still needs another reading to notice the last old copy exit. Landed in 6f1f9640f.
