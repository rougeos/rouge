---
id: T1689
title: Files — Review interrupted transfers after a restart
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T14:36Z
parent: T881
---

## Goal

After Files restarts, help the person check the source and destination of each interrupted transfer. Use the saved results from T1682. A copy or move can have finished before its final result was written.

Design this separately from T797. Show what is known and where to look without repeating the operation. Keep an operation that may still be active in another session distinct from a confirmed result.

## Done when

- [ ] Compare an uncertain copy and a move, including two similar names in different folders, in light and dark mode. Review the design with the owner.
- [ ] Show both exact locations, distinguish unstarted from uncertain work and avoid offering an action that could run the operation again. A later confirmed outcome replaces the uncertainty.
- [ ] After approval, check recovery, dismissal and a live update from another session on both Linux targets. Verify an installed restart without moving, replacing or removing any file again.
