---
id: T1340
title: Store — Share a pending app action across detail windows
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T851
---

## Goal

T1332 found two Update calls for the same app when separate detail windows shared a jobs subscription. Check the same case for Install, Remove and a delayed Cancel. Keep each window’s selection and offer independent.

Try the smallest way of keeping one action per app for this Store session, even before a reply and if the initiating window closes. A second app must remain usable. Preserve the existing checks for the current build, branch, source and installation. Keep Update All, other processes and the design separate.

## Done when

- [x] Reproduce and measure the overlap with independent detail readers. Compare the request count and inventory reads before and after, including navigation, a lost reply, a changed selection and the last reader leaving.
- [x] Exercise generated calls and strict types. Verify one followed Watch, cancellation of the exact acknowledged job only and no automatic second write. Show how to keep pending work through a window closing.
- [x] Review the change and verify the combined Linux runs and the code on main.

## Log

- 2026-12-24T08:29Z started
- 2026-12-24T08:30Z Reproduced before edits on 14cb7e2b9. With one followed Watch, two independent windows sent two requests each for Install, Update, Remove and Cancel. Closing the initiator before receipt aborted the write and re-enabled the other window.
  - Both detail and group actions recovered from a lost reply with a fresh empty Watch. Scripted busy evidence followed by 61 identical empty heartbeats kept both pending. This does not establish a real retention failure.
- 2026-12-24T08:34Z The Store session now keeps requests by app alongside its shared Watch. With two independent inventories, each action and the delayed Cancel sent once. Both windows made a fresh List at completion. The remaining window retained the request and received its acknowledgement after the initiating window closed.
  - A lost reply took one fresh Watch across the two windows and then two independent local reads. All 108 previous Store checks, strict types and structure passed in the initial replay. Adding permanent multi-window coverage.
- 2026-12-24T08:36Z T1341 will check the separate unchanged Watch case against the OS ten-minute retention interval. Keep the shared session work here.
- 2026-12-24T08:37Z Four multi-window regressions now pass with all 108 earlier Store checks. The returning page saw the original receipt, while an offer from another source could neither start a second install nor cancel that job. A second app started while the first reply was pending.
  - The last reader released the followed Watch and the remaining write. Both independent windows kept their offers and their own List, with no additional network Look on completion.
- 2026-12-24T08:38Z checked: Reproduce and measure the overlap with independent detail readers. Compare the request count and inventory reads before and after, including navigation, a lost reply, a changed selection and the last reader leaving.
- 2026-12-24T08:38Z checked: Exercise generated calls and strict types. Verify one followed Watch, cancellation of the exact acknowledged job only and no automatic second write. Show how to keep pending work through a window closing.
- 2026-12-24T08:38Z From a clean archive at 14cb7e2b9, the reviewed patch passed all 112 Store checks, strict types, structure and 12 bounded cases using generated Kit traffic. Identical empty heartbeats after a busy recovery reading remain separate in T1341.
  - The Store must construct one source and pass the same instance to every window. Kit shares readings by family and name, but only the observed instance gets the final cleanup. There is no production caller yet. Coordinator review and combined Linux checks remain.
- 2026-12-24T08:40Z Replayed the 12 generated cases before and after. Install, Update, Remove and Cancel each went from two calls to one. Closing the first window left its pending request with the other window.
  - Strict types, structure and 112 Store checks passed from a clean archive. Signed the same patch as 193b23671 after T1337. T1341 examines a conflicting reading separately.
- 2026-12-24T08:40Z blocked: Waiting for both Linux checks and landing by Kit after T1337.
- 2026-12-24T10:26Z unblocked
- 2026-12-24T10:26Z Verified 143745f4b on main at 076c9059f. The Apps tree matches de37be97c. The x86_64 checks finished after landing. T1354 records the jobs and Files window checks on both Linux targets.
- 2026-12-24T10:26Z checked: Review the change and verify the combined Linux runs and the code on main.
- 2026-12-24T10:26Z done

## Result

The Store now shares pending actions for the same app across windows. A different app can still proceed. Landed in 143745f4b.
