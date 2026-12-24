---
id: T1316
title: Store — Reopen during an installation or after a missed result
status: queued
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:34Z
parent: T851
---

## Goal

An installation can outlive the Store process. Recreate the controllers without carrying over any old request or subscription. Compare what a person can see or do when the first job list and the local inventory arrive in either order.

Use generated state and the reviewed Kit and Store code. Check a running job, a missed result, a job that expired, and a new offer for the same app. Keep the existing rule that only an acknowledged job may be cancelled. Do not decide on persistent receipts or change any live service or design.

## Done when

- [ ] Trace initial and later calls, including whether a stale offer can send a second request or obscure the current installation. Include a failed or dropped first reply, a second source and a stale callback from the prior process.
- [ ] Check that no request is resumed by guessing from the app ID or source. Report the limits on recovery and distinguish any code fault from decisions needed for the user experience.
