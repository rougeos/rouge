---
id: T814
title: Files — Keep transfers running when their windows change
status: in-progress
owner: Files transfer progress agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:38Z
parent: T797
---

## Goal

Coordinate independent copy and move operations in Files. A single operation owns its ID, progress and outcome. Opening, collapsing or closing a view cannot duplicate or cancel work. Start with one regular file per transfer.

Exercise the queue behind a controlled producer until Kit T800 is available. Respect the separate T799 lifetime decision. Never move across volumes by deleting a source.

## Done when

- [ ] Check multiple transfers, a bounded number running, a changing total, stale events, cancellation, a conflict with Keep Both and late success during cancellation. Show that each operation contributes once.
- [ ] Connect T798 and the actual T800 operation in isolated generated folders. Check source changes and refusal without replacing the destination on both architectures. Keep the visual integration in T797.

## Log

- 2026-12-23T12:36Z started: Building the Files queue over T798 with a controlled producer and no filesystem or window work.
- 2026-12-23T12:37Z Agreed Kit design read. A cancel request leaves the operation running until the result, including a possible success.
  - The queue will try two concurrent operations. A conflict releases its slot. Each explicit retry gets a fresh attempt and keeps the same operation ID.
- 2026-12-23T12:38Z Kit confirmed the proposed progress and result types. A shared copy writes zero bytes. Conflicts can have both sizes or neither.
  - Only a successful copy contributes written bytes once settled. An unpublished attempt will clear its count, and a stale action from an old view cannot affect its retry.
