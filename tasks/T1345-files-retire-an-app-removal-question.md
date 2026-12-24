---
id: T1345
title: Files — Retire an app removal question when its browser closes
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:48Z
parent: T771
---

## Goal

T1300 found that a retained Start or Cancel can still reach Kit between closing a browser and unmounting it. T1301 now adds app removal, and T1339 gives the browser a way to check its lifetime even if closing could not delete the saved row.

Check whether a delayed answer or an old confirmation can submit a new request in that interval. If so, use the existing lifetime to prevent it. A job Files has already sent still needs its result and a fresh inventory. Keep the two choices separate and the current design intact. Use generated data only.

## Done when

- [ ] Check the actual window owner and the app list, with two browsers. Include close, quit, failed row deletion and reopening before the reply. Distinguish a retained handler called by the test from a native press.
- [ ] Count starts, cancellations, inventory reads and removal submissions before and after closing. Keep other windows usable. Preserve accepted requests and refuse stale ones. Verify any code change with types, structure and both Linux runs.
