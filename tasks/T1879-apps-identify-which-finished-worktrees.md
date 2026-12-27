---
id: T1879
title: Apps — Identify which finished worktrees still have a file monitor
status: in-progress
owner: Apps inventory agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:48Z
parent: T1873
---

## Goal

Check how many Apps worktrees have a live Git file monitor. Distinguish completed assignments from previews and work still in use. Measure the potential saving before suggesting cleanup.

Keep all worktrees, files, reservations and monitors intact.

## Done when

- [ ] Match live file monitors to Apps worktrees and measure their combined footprint. Check which ones belong to finished assignments, accounting for any uncertain matches.
- [ ] Report the measured saving and the limits of the estimate. Identify the checks required before any future removal.

## Log

- 2026-12-27T00:48Z started
