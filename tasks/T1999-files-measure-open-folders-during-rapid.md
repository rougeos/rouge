---
id: T1999
title: Files — Measure open folders during rapid navigation on Linux
status: in-progress
owner: Files detail reader reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:41Z
parent: T1895
---

## Goal

Check the T1895 limit before List starts asking for details. Compare the current cache and the proposed limit on a Linux runner using generated folders and two readers.

Keep the trial separate from the pending List design. Identify what must finish before a fresh reader can make progress.

## Done when

- [ ] Compare both versions under stalled reads, count open folders through cancellation and shutdown, and check progress after an out-of-order release.
- [ ] Review the Linux evidence and record the remaining limits for List.

## Log

- 2026-12-27T07:41Z started: Reviewing the prior cap and setting up a generated Linux comparison using current Files. Counting retained directory descriptors, including after out-of-order release and shutdown.
