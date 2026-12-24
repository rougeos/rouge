---
id: T1449
title: Task Manager readings for a generated app on arm64
status: in-progress
owner: Task Manager reader agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:40Z
parent: T961
---

## Goal

Run the current read-only Task Manager controller with the installed Kit reader in a private arm64 test system. Use a generated test app seen in T1443 and the measurement method from T1249. The design and cross-account checks remain separate.

## Done when

- [ ] Compare what is visible before start, while running and after exit with the matching counters. Distinguish memory from CPU and suppress any comparison without both observation boundaries. Report the first missing link if the interface is unavailable.
- [ ] Keep raw names, counters and samples private. Use only the test account and generated app, no new grants, windows or changes to production files. Verify the guest has stopped.

## Log

- 2026-12-24T12:40Z started
