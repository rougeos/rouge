---
id: T1273
title: Store — Update an installed app and report which version is running
status: queued
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:13Z
parent: T851
---

## Goal

Use the guarded Update from T516 and Kit T1254 for the current app. Keep the set of account installations intact across all its branches. The service chooses the newest available build. T1252 checked the eligibility rules.

Share the Store action owner from T1271. Exercise the controller with generated replies only. Do not change the design, call a live service, or start a group update.

## Done when

- [ ] Apply the current page, source, inventory, app jobs and complete installation checks. Show which action reaches the generated recipient, including an image copy, an uncertain image inventory, a disabled branch source, an unknown update and a stale press.
- [ ] Send one Update for the whole set. Check a replacement installation, lost answer, no change, failure, and multiple open builds. Reconcile against local evidence without a network lookup or automatic retry. Distinguish next launch from already running the new build.
