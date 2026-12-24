---
id: T1366
title: Settings and Store — Follow an update preference through closing and reopening Settings
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:37Z
parent: T1260
---

## Goal

Use both live controllers against one generated service. Close the last Settings reader during SetUpdates, then reopen before the reply. Keep the Store reading throughout.

Try a fast second press and a delayed or lost first answer. Check whether the setting can silently revert or one press can write twice. Use isolated generated inputs only.

## Done when

- [ ] Trace confirmed and pending values, submitted calls, job changes, subscribers and cleanup for both apps. Distinguish independent delayed readings from a persistent disagreement or wrong write.
- [ ] Compare the traces with the actual service ordering rules. Share a bounded replay and recommend an implementation change only if a reachable case needs it.

## Log

- 2026-12-24T09:37Z started
