---
id: T1205
title: Files — Close a browser even if the window database refuses a write
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T856
---

## Goal

Closing a browser ends its controller before removing the saved window from SQLite. If the write fails, Files may never dismiss the window or open the next one. Reproduce this with a generated database and a competing writer.

Keep the window lifecycle independent of that last write. A real sign-out still retains windows. Protect live transfers and dialogs and make a later Activate usable. Do not introduce a retry or a new recovery policy.

## Done when

- [x] Show the current behavior when retiring an active browser and a pending restore fails. Include the next activation and the state of the session, database, transfers and dialogs.
- [x] If reproduced, make the smallest nonvisual correction. Keep actual save errors distinct from success, avoid logging names or paths and exercise ordinary Close and sign-out as controls.
- [x] Review and verify the change on both Linux targets before landing. Name what happens to a saved row when the database cannot be changed.

## Log

- 2026-12-24T03:36Z started
- 2026-12-24T03:36Z A browser marks its controller finished before removing the stored row. The current close handler clears the active controller and dismisses the window only after the removal returns. The same risk applies to a pending restore. Checking both paths with a locked generated database.
- 2026-12-24T03:38Z The explicit Close handler calls finish or retire before dismissing. The controller disables itself first and its database transaction starts with BEGIN IMMEDIATE. I will hold that lock on a separate connection and observe the next Activate, a live draft and a transfer through the existing startup fixture.
- 2026-12-24T03:39Z A competing SQLite writer reproduced SQLITE_BUSY (5) on f2de64562. Neither active Close nor pending Close dismissed the window. Active Close left the controller disabled and ignored Activate. Pending Close allowed Activate, but the old callback then retired the new key. A rejected initial render also lost its original exception when cleanup hit the lock and blocked activation.
  - The held transfer and Save request survived. Healthy Close retired only its key. Session end kept the row. I will guard the explicit retirement paths and keep sign-out unchanged.
- 2026-12-24T03:39Z checked: Show the current behavior when retiring an active browser and a pending restore fails. Include the next activation and the state of the session, database, transfers and dialogs.
- 2026-12-24T03:40Z The two-file draft guards explicit retirement and preserves the original error when cleaning up a failed Open. The final session handler is unchanged. Three new checks failed on f2de64562 and passed on the draft. The macOS launch group passed 52 checks with 10 Linux-only skips.
  - Both locked Close paths now dismiss once. The next Activate after unlocking opens a fresh browser. A stale Close leaves its key alone, and a healthy Close removes just that fresh key. A subsequent session end retains both the refused row and a live key without another retirement attempt.
- 2026-12-24T03:42Z Files strict types and the startFiles component and controller structure check passed on Mac. The independent Linux launch run is still waiting for one of the three shared slots, with a 150-second ceiling including the run.
- 2026-12-24T03:42Z checked: If reproduced, make the smallest nonvisual correction. Keep actual save errors distinct from success, avoid logging names or paths and exercise ordinary Close and sign-out as controls.
- 2026-12-24T03:42Z The Linux attempt ended after 150 seconds in the shared queue, before acquiring a slot. No Linux check ran in this attempt. The controlled baseline, draft comparison and Mac regression results are ready for review.
- 2026-12-24T03:42Z blocked: Waiting for Apps review and the independent Linux checks. The saved row remains if SQLite refused its deletion.
- 2026-12-24T03:43Z Coordinator reproduced the locked Close on both paths. The original render error also disappeared behind a failed cleanup. All three cases now pass on macOS. The Save draft and transfer stayed live.
  - The full Linux run has waited over 170 seconds for one of three shared slots. It has a seven minute limit including the tests. Using that one run for both reviews.
- 2026-12-24T03:47Z The full local Linux run reached its 420 second limit before acquiring a slot. Three virtual machine tasks held the three shared slots for over five minutes together.
  - Combined the Files and expanded image and menu checks in a single bounded retry under the shared lock. No change to machine limits.
- 2026-12-24T03:50Z The combined Linux arm64 retry has waited over three minutes. No tests have started in this attempt. Continuing with the window handoff review in T1209.
- 2026-12-24T03:53Z Signed and verified eef687add on kit/t1205-close after comparing the exact patch with the macOS replay. It merges cleanly with 3e752bd08. Asked Kit to include it in the next available joint build while the local Linux run waits.
  - When SQLite refuses deletion the old row remains on disk. Only an explicit matching key can reopen it. A fresh Activate opens a new window after writes resume.
- 2026-12-24T03:53Z blocked: Signed eef687add. Waiting for local Linux results, both hosted Linux checks and landing with Kit.
- 2026-12-24T03:54Z The shared arm64 run started after 366 seconds and passed 521 Files checks in 19 seconds. One absent-helper case was skipped because the helper was present. Scoped types, structure and all three locked database regressions passed.
  - Kit accepted the patch as b6afbbad6. Compared every Apps file with the reviewed merge. Both hosted results and landing are still required.
- 2026-12-24T03:54Z blocked: Kit has the reviewed patch at b6afbbad6. Waiting for both hosted Linux checks and landing.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 2c0e8ccd4 on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review and verify the change on both Linux targets before landing. Name what happens to a saved row when the database cannot be changed.
- 2026-12-24T05:06Z done

## Result

A browser closes even when the database cannot delete its saved row. That row can remain on disk. The session retires the closed browser and the next ordinary launch starts a fresh row.
