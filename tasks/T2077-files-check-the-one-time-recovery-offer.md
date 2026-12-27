---
id: T2077
title: Files — Check the one-time recovery offer with two saved windows
status: queued
owner: apps-crash-recovery
area: apps
created: 2026-12-27
updated: 2026-12-27T13:43Z
parent: T1678
---

## Goal

Model the choice in T1678 (D559) against Files’ saved windows and launch requests. Offer to reopen windows once on a manual launch only after a confirmed Files crash. Keep unknown exits quiet and retain recoverable state.

Use controlled evidence while Kit investigates. Keep this a private check of behavior with no changes to the installed app or its windows.

## Done when

- [ ] Exercise confirmed crash, ordinary quit, sign-out, unknown exit, fresh launch after a failed start, forced close, duplicate requests, background launch and a late desktop restore. Check that the offer only names windows lost in the relevant run and never appears twice.
- [ ] Show what protects the rows and how to match a run, key and placement. Record any missing Kit input and preserve unrelated records and transfers. Provide an isolated replay.
