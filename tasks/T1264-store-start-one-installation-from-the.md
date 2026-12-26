---
id: T1264
title: Store — Start one installation from the current app page
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T851
---

## Goal

Connect the first nonvisual Store action to Kit T1254, using the inventory and offer already read for the current app. A double press, a stale page or a lost reply must never install an unintended or additional build. D410 places Install on the app page.
Use generated service replies through Kit only. No real installation, live service, preview edit or new interface. Keep the later update and removal actions separate.

## Done when

- [x] A fresh matching offer, complete inventory and current job reading allow one Install with the shown source and commit. Check two sources, a stale positive reply with incomplete system inventory, refresh, rapid repeated activation, a different visit to the same page, and changed builds.
- [x] Reconcile an accepted job, a job reported before the reply, Changed, a refusal and an uncertain response without automatic writes or an implicit network lookup. Exercise the existing Store readers, check types and tests, and report the remaining installed and design dependencies.

## Log

- 2026-12-24T05:52Z started
- 2026-12-24T05:54Z Prepared the Store on 46e65381a with separate local overlays for the Kit job methods at 58dc1475c and the T1261 reader. The current page already validates the offered build and the enabled source. Install also needs a complete system listing and a current Watch reading at the press.
- 2026-12-24T05:56Z The T1261 reader skips duplicate heartbeats. After a lost reply, waiting for a different snapshot could strand an empty queue. OS T516 supports a one-time local Watch read. I will check the newer live reading first and keep uncertain work blocked until local evidence is fresh.
- 2026-12-24T05:59Z The initial checks confirmed the one-press guard through same-page returns and a same-turn Refresh or Watch change. The first Access fixture after completion missed its branch. I will supply it, separate pending work by app and cover reconnect after a job expires.
- 2026-12-24T06:01Z All 62 Store tests, scoped TypeScript and controller checks passed on the combined copy. A second app could start during a long download. Finishing the first left the second page unchanged. Reopening the first reconciled its job locally.
  - An expired job after reconnect and a failed one-time Watch were exercised separately. The failed read stayed uncertain until an explicit reload. A newer active job blocked an older empty answer.
- 2026-12-24T06:01Z checked: A fresh matching offer, complete inventory and current job reading allow one Install with the shown source and commit. Check two sources, a stale positive reply with incomplete system inventory, refresh, rapid repeated activation, a different visit to the same page, and changed builds.
- 2026-12-24T06:03Z The final replay passed all 63 Store tests, scoped TypeScript and controller structure. A delayed job check was discarded on a source switch. List and Access followed a confirmed installation. No network Look or second write ran automatically.
  - The three-file proposal in build/t1264/review.patch matches the replay. The Kit and T1261 overlays were checked and removed from the worktree. Run bash build/t1264/replay with the pinned sources.
  - The controller keeps requests through page navigation during one mount. Installed and signed caller checks need OS T516, Kit T1254, T1261 and the Store design work under T508 and T851.
- 2026-12-24T06:03Z checked: Reconcile an accepted job, a job reported before the reply, Changed, a refusal and an uncertain response without automatic writes or an implicit network lookup. Exercise the existing Store readers, check types and tests, and report the remaining installed and design dependencies.
- 2026-12-24T06:03Z blocked: Awaiting Apps coordinator review and shared verification with Kit T1254 and T1261.
- 2026-12-24T06:04Z Reviewed and signed 0a838b5f0, dependent on Kit T1254, T1220, T1233 and T1261. Replayed strict types, structure and all 63 Store tests.
  - An independent generated socket closed without replying to Install. Two rapid presses and a later old callback sent one exact build. The only subsequent calls were Watch and List. All sockets closed. No new Look or write. No installed Store exercised.
- 2026-12-24T06:04Z blocked: Waiting for the shared run with Kit T1254, T1220, T1233 and T1261, then review on main.
- 2026-12-24T08:52Z blocked: Landed on main in 6e55964f7. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 6e55964f7. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

The Store requests the displayed build once and checks local state when the reply is missing. Landed in 6e55964f7.
