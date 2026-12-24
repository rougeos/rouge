---
id: T1256
title: Store — Keep job progress and failed apps clear through Update All
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:39Z
parent: T851
---

## Goal

OS has confirmed that an automatic download can yield to a person’s request. Its next progress value may start over. Update All can also finish while one or more app updates failed. Check how to represent these outcomes using T516 jobs.

Exercise generated snapshots through the private Store trial only. Keep the real service and design unchanged.

## Done when

- [ ] Follow jobs across full snapshots, including an automatic download returning to waiting, a manual job, a cancellation that arrived too late and a new observer. Keep progress attached to the correct job.
- [ ] Check success, partial completion and failure of every part, a shared runtime, an interrupted job and retained completed parts. Keep individual failures available and avoid counting the parent as another app. Report any missing service facts or Kit needs.

## Log

- 2026-12-24T05:37Z started
- 2026-12-24T05:39Z T516 at 9b99af1b5 sends a replacement list on each changed Watch answer. Downloading can restart between two answers without an observed Waiting row.
  - The service keeps its parent link internally. The published job has no parent field, so the trial will compare histories with identical visible rows and different group membership.
