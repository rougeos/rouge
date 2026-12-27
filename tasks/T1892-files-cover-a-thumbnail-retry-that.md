---
id: T1892
title: Files — Cover a thumbnail retry that outlives its reader
status: in-progress
owner: Files retry test agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:21Z
parent: T1884
---

## Goal

Add a deterministic regression for the retained work observed in T1884. Delay one folder refresh, remove many thumbnail requests, leave another reader in place and verify when each answer settles. Use the Files test harness and real cache logic without timing garbage collection.

The implementation is separate. Keep this change to tests only.

## Done when

- [ ] Show that the current test fails on the parent while the actual refresh is still held. Confirm departing readers settle without another decode, the remaining row keeps its retry and a replaced file never receives old pixels.
- [ ] Hand the coordinator a focused test diff and command. Compare the combined change with the original failure before sending to Kit.

## Log

- 2026-12-27T01:21Z started
