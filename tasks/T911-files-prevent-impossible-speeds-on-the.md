---
id: T911
title: Files — Prevent impossible speeds on the first copy update
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:21Z
parent: T814
---

## Goal

The Kit reporter can deliver zero and the current byte count in the same poll. A generated 16 MiB first poll at 100 ms showed 800,000 MiB/s in Files. The combined view inherited it. The time between callbacks cannot measure the time spent copying.

Use a measured interval. Keep unknown speed distinct from a real stall. Leave discovery, queue delays, renaming and finalization out of active copy speed.

## Done when

- [ ] Show the old behavior and verify a realistic first poll, slow preparation, a delayed poll, two simultaneous jobs and late updates after cancellation. Preserve individual and combined speed, progress and finalization.
- [ ] Review the change with Kit, verify the two Linux targets and land the corrected meter or producer.

## Log

- 2026-12-23T16:21Z started
