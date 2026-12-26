---
id: T1652
title: Store — Follow an app that closes while its page stays open
status: queued
owner: Store inventory agent
area: apps
created: 2026-12-26
updated: 2026-12-26T13:00Z
parent: T851
---

## Goal

T1445 showed that an open Store page could still offer to restart an app after its last old window closed. Use the service signal from OS T1448 and Kit T1527 to reread the local list. Keep the current job, selected source and page intact.

## Done when

- [ ] Exercise a view that stays open through an exit, another launch, removal and a second update. Check a late list, a missing mark, a failed read, a reconnect and a service without the new fields.
- [ ] Compare marks by value on each Watch and List reply. No network lookups or polling for this refresh. Prevent repeat reads on a missing observation, suppress unconfirmed restart advice and keep old information labelled as stale on failure.
- [ ] Review the controller in the shared Store session. Verify both Linux architectures with the published service reader before landing.

## Log

- 2026-12-26T13:00Z Reviewed the OS proposal at eab54dcc8. The mark covers all open builds in this account, including a removed app. A change should reach watchers within two seconds. A known Watch can recover a missing List mark. A repeated missing reading must not start a loop.
  - On main the Store currently checks on return and after a job, with no notice of later exits. T1448 and T1527 are still on the integration branch.
