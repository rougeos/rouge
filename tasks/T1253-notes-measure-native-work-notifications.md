---
id: T1253
title: Notes — Measure native work notifications for short saves
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:35Z
parent: T978
---

## Goal

The protection tried in T1251 would announce and clear work once per successful edit. Measure what these transitions cost using Linux Kit and a generated SQLite workload. Determine what can be measured without the real login service.

Use an isolated test with no Notes preview, desktop session or account data. Keep actual session shutdown and force quit outside this measurement.

## Done when

- [ ] Compare ordinary writes with brief registration and clearing through Kit. Check a burst and paced edits. Record the number of native calls, any observable thread starts and distribution of handler times. Distinguish a private or absent login service from an installed desktop.
- [ ] Report an evidence-based recommendation for T978 and the smallest framework need if any. Do not adopt a new public API or change the preview.

## Log

- 2026-12-24T05:34Z started
- 2026-12-24T05:35Z A published Linux arm64 Kit module is already available from T1182. Its work registration and login-service line logic match the current path. The local guest has strace but lacks the dbus-daemon required by Kit’s stand-in. I’ll compare a private missing bus and a simulated sandbox root, without the guest’s system or session sockets.
