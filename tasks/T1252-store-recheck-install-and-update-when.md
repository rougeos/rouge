---
id: T1252
title: Store — Recheck Install and Update when the system app list is incomplete
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:33Z
parent: T851
---

## Goal

The job model from T851 predates the partial system inventory in T1162. Check which operations it would offer when List and Look disagree about an app.

Use generated replies with the current Kit readers and the existing job trial. Check a lost reply and a subsequent Retry. Keep the real Store, service and preview untouched.

## Done when

- [ ] Replay known and incomplete inventories with current and older responses, an account copy and a system copy. Include two sources and a catalog change between reading an offer and activating it.
- [ ] Show which activations reach the simulated recipient. If one can act on missing evidence, prepare and check a minimal correction in the private trial. Preserve current permitted operations, fresh retries and the rule that Store removal keeps data.

## Log

- 2026-12-24T05:32Z started
- 2026-12-24T05:33Z Compared T851 with current Kit and the OS Stage B work at c0f57a4ba. Missing image_apps reads as not-known. Older replies can still say yes or update.
  - The newer OS service expects the full installation set for Remove. Its jobs use person or itself. Main Kit still exposes the read calls only. The controlled replay will supply Stage B facts separately and preserve a copy of the earlier trial.
