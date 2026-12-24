---
id: T1273
title: Store — Update an installed app and report which version is running
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T851
---

## Goal

Use the guarded Update from T516 and Kit T1254 for the current app. Keep the set of account installations intact across all its branches. The service chooses the newest available build. T1252 checked the eligibility rules.

Share the Store action owner from T1271. Exercise the controller with generated replies only. Do not change the design, call a live service, or start a group update.

## Done when

- [x] Apply the current page, source, inventory, app jobs and complete installation checks. Show which action reaches the generated recipient, including an image copy, an uncertain image inventory, a disabled branch source, an unknown update and a stale press.
- [x] Send one Update for the whole set. Check a replacement installation, lost answer, no change, failure, and multiple open builds. Reconcile against local evidence without a network lookup or automatic retry. Distinguish next launch from already running the new build.

## Log

- 2026-12-24T06:17Z started
- 2026-12-24T06:18Z Compared the signed Store actions at 9e5b8313b with T1252 and the Apps service. Update takes the current installation set and allows a same-build change when List says yes. Every branch needs an enabled source.
  - Update and Remove may both be available on one page. I’ll let one press retire both and keep the current List’s open builds and restart answer separate from the job’s result.
- 2026-12-24T06:21Z The existing 78 Store checks passed with the new shared action guard. Added five generated Update cases. A check that read the job during a pending List initially found no selected page. It now checks that Update stays unavailable during that read and inspects the job once the page returns.
  - All 83 checks, scoped TypeScript and controller structure passed. The probe sent Update for both installations on an account copy over a system app, withheld it for image-only and uncertain inventories, and allowed only one Update or Remove in either order.
- 2026-12-24T06:21Z checked: Apply the current page, source, inventory, app jobs and complete installation checks. Show which action reaches the generated recipient, including an image copy, an uncertain image inventory, a disabled branch source, an unknown update and a stale press.
- 2026-12-24T06:22Z Store type and structure checks and all 84 generated tests passed on a clean replay of T1271 with T1254 and T1261. A changed branch, a direct refusal, an early failed or unchanged job and a lost answer led to local checks with no automatic Update or network Look.
  - Two different open builds with matching version text kept their own counts. The current restart answer moved from true to unknown to false while the older completed job still said true. Verified and removed both temporary dependencies. Two unstaged Files remain in the Store worktree for review.
- 2026-12-24T06:22Z checked: Send one Update for the whole set. Check a replacement installation, lost answer, no change, failure, and multiple open builds. Reconcile against local evidence without a network lookup or automatic retry. Distinguish next launch from already running the new build.
- 2026-12-24T06:22Z blocked: Awaiting Apps review and joint verification with T1271, T1261 and Kit T1254.
- 2026-12-24T06:24Z Reproduced the 84 passing checks. In a separate generated socket test I held the Update answer, tried Remove in the same render and replaced a branch. The socket received one Update, no Remove and only local reads after the lost answer. All connections closed.
  - Reviewed and signed 18e90a3d2 on the work branch. The real update and its restart indication remain untested.
- 2026-12-24T06:24Z blocked: Waiting for the joint Linux checks with T516, T1254, T1261 and T1271 before landing.
- 2026-12-24T08:52Z blocked: Landed on main in 667987584. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 667987584. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

A Store update covers all selected account branches and distinguishes an update that takes effect on the next start. Landed in 667987584.
