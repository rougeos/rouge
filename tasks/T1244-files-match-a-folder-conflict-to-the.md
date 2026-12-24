---
id: T1244
title: Files — Match a folder conflict to the exact child file
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:16Z
parent: T797
---

## Goal

In T1242 the conflict for a nested file used its two sizes but named the top folder. A Keep Both request would have changed the top folder.

Try the smallest way for a folder transfer to preserve the exact conflict across every view and apply a choice to only that file. Keep folder commands disabled while publication, Stop and recovery remain open.

## Done when

- [ ] Reproduce the mismatch in a private trial. Compare two identical child labels in different folders, a non-text name and a changed destination while a choice is pending.
- [ ] Demonstrate a safe choice with the existing regular-file operations. Show the final tree and byte counts after a second conflict. Preserve the original request, the other writer’s file and every source.

## Log

- 2026-12-24T05:15Z started
- 2026-12-24T05:16Z The existing queue derives the conflict label, proposal comparison and next target from the root job. Testing an immutable destination and attempted name for the current child.
  - The original producer and Kit no-replace operation stay unchanged. The trial will compare the signed queue with an isolated copy and keep the root request and identity proofs intact.
