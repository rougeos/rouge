---
id: T1993
title: Settings — Share nearby network observations with setup
status: in-progress
owner: Settings reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:16Z
parent: T498
---

## Goal

Use Kit’s fake network service to check what two visible readers cost and what remains after each closes. Compare the current connection with nearby results when a reader returns.

Keep the comparison private. Use generated data only. Do not open a real network, send credentials or log network names.

## Done when

- [ ] Check the two close orders, retaining a reader for the current connection alone and reopening after a change. Count observations and remaining work.
- [ ] Repeat the comparison, check which behavior the public interface guarantees and report any missing capability to Kit.

## Log

- 2026-12-27T07:16Z started: Measure how two readers share the public Kit fake with generated data, then close in either order and reopen with new state.
