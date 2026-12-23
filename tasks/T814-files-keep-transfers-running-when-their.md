---
id: T814
title: Files — Keep transfers running when their windows change
status: queued
owner: Files transfer progress agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:34Z
parent: T797
---

## Goal

Coordinate independent copy and move operations in Files. A single operation owns its ID, progress and outcome. Opening, collapsing or closing a view cannot duplicate or cancel work. Start with one regular file per transfer.

Exercise the queue behind a controlled producer until Kit T800 is available. Respect the separate T799 lifetime decision. Never move across volumes by deleting a source.

## Done when

- [ ] Check multiple transfers, a bounded number running, a changing total, stale events, cancellation, a conflict with Keep Both and late success during cancellation. Show that each operation contributes once.
- [ ] Connect T798 and the actual T800 operation in isolated generated folders. Check source changes and refusal without replacing the destination on both architectures. Keep the visual integration in T797.
