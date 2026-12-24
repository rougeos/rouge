---
id: T1433
title: Files — Measure what a 32 MiB thumbnail cache could keep across three views
status: queued
owner: Files picture agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:06Z
parent: T524
---

## Goal

T938 used a small allowance and two sizes. T1425 measured a larger picture in Columns. Check the proposed allowance in T939 with the existing thumbnail reader, generated pictures and all three sizes. Count the space the cache actually consumes.

## Done when

- [ ] Measure the index and files separately. Report warm hits and work repeated when returning to list and large icons after visiting column pictures. Compare with the same traversal without Columns.
- [ ] State the limits of the measurements and whether a different admission rule appears worth trying. Keep this a disposable trial with no changes to the cache policy, the design or saved user files.
