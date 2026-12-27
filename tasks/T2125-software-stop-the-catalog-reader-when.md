---
id: T2125
title: Software — Stop the catalog reader when its worker ends
status: queued
owner: apps-reader-exit
area: apps
created: 2026-12-27
updated: 2026-12-27T16:17Z
parent: T2069
---

## Goal

T2106 stopped an import on request. Check what happens if the worker ends while Software stays open and the native helper still has output to send.

Use a generated catalog and the checkout reader. Compare normal completion, cancellation and an unexpected worker exit. Keep unfinished results private.

If a helper outlives the worker, try a bounded way to close it and replay the same cases. Keep the installed checks in T2069.

## Done when

- [ ] Record helper exit and timing for each case, with an independent observer and a cleanup deadline. Check that a second import can complete.
- [ ] Show which process owns shutdown and whether partial data can replace a complete result. Give a replay and identify which installed checks remain.
