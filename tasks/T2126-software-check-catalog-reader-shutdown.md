---
id: T2126
title: Software — Check catalog reader shutdown inside a Linux app worker
status: in-progress
owner: apps-reader-linux
area: apps
created: 2026-12-27
updated: 2026-12-27T16:24Z
parent: T2069
---

## Goal

Kit normally runs app JavaScript in a worker. Compare a reader started there with one started by a shorter-lived parser worker inside it.

Use the existing Linux checkout reader and generated inputs. Check stopping the parser while the app remains open, canceling the import and losing the app worker.

Keep receipts of exit and collection separate. Leave the signed app and its service checks to T2069.

## Done when

- [ ] Compare both owners, include a completed retry and confirm the observer leaves no processes. State what is simulated.
- [ ] If an exited child stays in the process table, identify which context can collect it and what to check with Kit. Give a reproducible trial.

## Log

- 2026-12-27T16:24Z started: Comparing a parser worker and its parent app worker as owners of the same generated Linux catalog read. Checking both exit and collection from outside Node.
