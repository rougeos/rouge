---
id: T2199
title: Files — Recover a hidden conflict when someone asks transfers to finish
status: queued
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T21:24Z
parent: T856
---

## Goal

In T2191 a second refusal to save a name conflict leaves both readers unable to offer the choice. Finish can wait forever after the lock clears. Check whether an explicit Finish gives the original queue a safe chance to publish that choice.

Use the landed controller with generated operations and two readers in a private comparison. Keep the transfer window design, shutdown policy and live sources unchanged.

## Done when

- [ ] Compare release before and after Finish, including Cancel Finish and asking again. Record which choices appear, which writes run, what survives reopen and whether the recording host can quit.
- [ ] Try one bounded write on an explicit request, only for a live unresolved conflict. Check Stop, supersession, a changed batch and continued contention. No polling, replay of file operations or implicit answers. State the remaining limits.
