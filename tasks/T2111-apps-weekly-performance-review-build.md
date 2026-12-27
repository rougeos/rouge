---
id: T2111
title: Apps weekly performance review — Build waits, Files and Software
status: queued
owner: apps-perf-review
area: apps
created: 2026-12-27
updated: 2026-12-27T15:27Z
parent: T118
---

## Goal

Compare the cost of getting a change through the shared builds with what people wait for when opening Files and searching Software. Revisit T717 after the latest combined builds and the first streaming import.

Use recent local measurements, completed run records and generated examples. Keep installed results, headless checks and private trials separate.

## Done when

- [ ] Measure recent build or queue waits with sample sizes and indicate where the time went. Distinguish a change waiting for a shared build from the time to run it.
- [ ] Recompute representative user-visible costs from recent data for Files and Software. Rank a short list of bottlenecks with the expected benefit, evidence and a first check for each.
