---
id: T1362
title: Files — Reserve one source name while a move is in progress
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:26Z
parent: T1356
---

## Goal

Apply the T1356 comparison to the browser commands. Exclude a second Move, Trash or Rename consuming the same parent and exact name for the duration of the native operation only.

Keep separate hard links, copies and unrelated moves working. Release even on failure or after the browser closes. Leave external changes to Kit identity checks and destination verification.

## Done when

- [ ] Exercise competing browser commands in both orders. Verify exact names, unrelated operations, queue retry and cancellation, release on failure and closure. Review the reachable callers of each destructive operation.
- [ ] Reproduce the T1353 overlap on the updated Files tree, check the two Linux targets and compare the resulting files on main.

## Log

- 2026-12-24T09:26Z started
