---
id: T1992
title: Files — Hold a folder walk callback across Stop
status: in-progress
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:16Z
parent: T1989
---

## Goal

Check when traversal can safely acknowledge Stop. In T1989 the acknowledgment was simulated. Use a small temporary folder tree and a delayed callback to check the assumption.

Keep the experiment private. Do not change the shipped transfer engine, schema or interface.

## Done when

- [ ] Try a callback that has yet to start work and a write already in flight. Check for late changes to the destination or new file requests after acknowledgment.
- [ ] Repeat the test and distinguish evidence about the real files from assumptions about traversal and recovery.

## Log

- 2026-12-27T07:16Z started: Checking the current Files and Kit transfer boundaries before holding callbacks and measuring changes on a tiny generated tree.
