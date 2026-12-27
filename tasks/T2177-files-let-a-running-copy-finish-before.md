---
id: T2177
title: Files — Let a running copy finish before moving window state
status: queued
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T19:34Z
parent: T1207
---

## Goal

T2090 found that moving to a newer database version could prevent an older Files process from recording a transfer it had already started. Kit has since cleared the reserved store for use.

With generated databases and a recording transfer producer, have the older Files queue claim and finish a copy as a second opener tries the T2090 migration. Locate the earliest safe point for the change. Do not choose how to restore backups or what to show on launch.

## Done when

- [ ] Compare a version change during a claimed copy with an opener that waits for the result. Read the final transfer and window records on reopen. Check that no copy starts twice.
- [ ] Show what happens if an older writer arrives between checking for work and changing versions. State what Files can decide from the records alone and any need for help from the launcher.
