---
id: T2105
title: Files — Keep a closed folder out of both recovery paths
status: in-progress
owner: apps-crash-recovery
area: apps
created: 2026-12-27
updated: 2026-12-27T15:13Z
parent: T1678
---

## Goal

Two controls in T2100 brought back a closed folder when Files relied on stale ownership or a placement alone. Try the smallest change to the simulated Files dispatcher that keeps an explicitly closed folder closed.

Keep saved data if the evidence is uncertain. An unrelated folder and a new window in the same position must keep working. Use the Kit T2075 candidate with generated data only.

## Done when

- [ ] Show both controls fail without the change. Repeat the partial restore, replacement and second launch with the proposed guard. Keep offers for eligible folders.
- [ ] Separate protection within one run from what can be established after restart with a failed write. Identify any outstanding evidence needed for integration and leave installed apps and previews alone.

## Log

- 2026-12-27T15:13Z started: Reproducing the two T2100 failures with Kit 9471f90c9. Testing a shared key and placement check for both paths, with a fresh process to distinguish a recorded Close from evidence held only in memory.
