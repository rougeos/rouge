---
id: T1273
title: Store — Update an installed app and report which version is running
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:21Z
parent: T851
---

## Goal

Use the guarded Update from T516 and Kit T1254 for the current app. Keep the set of account installations intact across all its branches. The service chooses the newest available build. T1252 checked the eligibility rules.

Share the Store action owner from T1271. Exercise the controller with generated replies only. Do not change the design, call a live service, or start a group update.

## Done when

- [x] Apply the current page, source, inventory, app jobs and complete installation checks. Show which action reaches the generated recipient, including an image copy, an uncertain image inventory, a disabled branch source, an unknown update and a stale press.
- [ ] Send one Update for the whole set. Check a replacement installation, lost answer, no change, failure, and multiple open builds. Reconcile against local evidence without a network lookup or automatic retry. Distinguish next launch from already running the new build.

## Log

- 2026-12-24T06:17Z started
- 2026-12-24T06:18Z Compared the signed Store actions at 9e5b8313b with T1252 and the Apps service. Update takes the current installation set and allows a same-build change when List says yes. Every branch needs an enabled source.
  - Update and Remove may both be available on one page. I’ll let one press retire both and keep the current List’s open builds and restart answer separate from the job’s result.
- 2026-12-24T06:21Z The existing 78 Store checks passed with the new shared action guard. Added five generated Update cases. A check that read the job during a pending List initially found no selected page. It now checks that Update stays unavailable during that read and inspects the job once the page returns.
  - All 83 checks, scoped TypeScript and controller structure passed. The probe sent Update for both installations on an account copy over a system app, withheld it for image-only and uncertain inventories, and allowed only one Update or Remove in either order.
- 2026-12-24T06:21Z checked: Apply the current page, source, inventory, app jobs and complete installation checks. Show which action reaches the generated recipient, including an image copy, an uncertain image inventory, a disabled branch source, an unknown update and a stale press.
