---
id: T1637
title: Files — Commit transfer requests before starting the engine
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-26
updated: 2026-12-26T12:23Z
parent: T881
---

## Goal

D529 makes SQLite the source of transfer requests. Integrate the current selection checks and queue with one committed request per group, then claim each item once before running the producer.

Start with regular files and the existing operation boundaries. Keep earlier sessions’ uncertain outcomes available by source and destination. Preserve the checks for Move. Do not add a second copy mechanism or a new window.

## Done when

- [ ] Use the existing Files database and a compatible migration. Exercise the real admission boundary. A failed request write cannot start work, and only a successful claim can dispatch an item.
- [ ] Interrupt after publication and before the outcome write. Reopen, show both locations in the recovery reading and observe no retry, overwrite or deletion. Check multiple readers and cancellation without regressing ordinary copy and move.
- [ ] Review the exact staged change and run the applicable Linux checks on both architectures before landing.

## Log

- 2026-12-26T12:23Z started: Tracing the approved selection and queue boundary on e9c5898f6 and preparing an isolated Files worktree.
