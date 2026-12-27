---
id: T2191
title: Files — Recover a name conflict after a temporary lock without repeating a transfer
status: queued
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T20:27Z
parent: T856
---

## Goal

Fix the queue failure in T2190. A temporary writer can prevent the observed name conflict reaching either live reader. The queue then waits for a choice nobody can make.

Advance the saved state only after a matching write. Give the original live job one bounded chance to save the same conflict after a transient lock. A stale callback must never revive a canceled, replaced or retired job. Never retry a file operation or automatically choose a new name. Keep persistent errors as evidence and leave the window and shutdown policy unchanged.

## Done when

- [ ] Reproduce the invisible choice with the old queue. Once the lock clears, both readers can resolve the same conflict. Only an explicit Keep Both can start a fresh attempt.
- [ ] Check Stop, close, failed writes, unrelated activity, stale attempts and a lock that stays busy. Bound the number of writes and leave no scheduled retry after the owner ends. Verify saved results on reopen.
- [ ] Review the focused changes with Apps. Confirm both Linux architectures and the landed source with Kit.
