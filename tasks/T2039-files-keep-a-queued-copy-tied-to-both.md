---
id: T2039
title: Files — Keep a queued copy tied to both original mounts
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T11:58Z
parent: T2031
---

## Goal

T2033 found that the current queue omits mount information. Before connecting the OS service, try a small change to the actual Files queue in a private copy with generated data. Start with two requests waiting behind the same running transfer. Remove or remount one destination before its request starts.

Keep the other transfer running. Cover the handoff from the committed database row to the producer, a conflict retry and reopening the database. A reported copy belongs to the original attempt. Never remove a source or let an old request use a new mount.

## Done when

- [ ] Use the current queue and SQLite request store. Reproduce the gap with generated data. Show whether a mount change before claim, while waiting or on a retry can make a producer use another disk.
- [ ] Check a late answer, a second unaffected job and a fresh process. Keep live access out of stored history and report the smallest change that protects both endpoints, with replay steps and remaining limits.

## Log

- 2026-12-27T11:58Z started: Inspecting queue admission, SQLite claims, conflicts and restart behavior before trying both endpoint bindings in a private copy.
