---
id: T1742
title: Files — Compare two thumbnail cache sizes across views
status: in-progress
owner: Files thumbnail agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:47Z
parent: T1735
---

## Goal

Choose a useful starting size for the cache in T1735. Replay the same generated visit at 32 MiB and approximately 100 MB, including the database overhead. Keep the owner’s least recently used rule from T939.

Separate the measurements from a decision about the default. Compare List, Large Icons and Columns at the same scale and in the same order.

## Done when

- [ ] Report the actual disk cost and how many pictures need decoding again after switching views and reopening. Explain any differences from the private List trial and how the images were produced.
- [ ] Put the measured tradeoff and recommendation in the owner’s inbox. Record the chosen budget with the storage rules in the Files spec.

## Log

- 2026-12-26T17:46Z started
- 2026-12-26T17:47Z The six generated source patterns in T1433 give 18 measured output sizes. I will replay their order with same-length RGBA records and the T1735 worker, one temporary database at a time. This isolates eviction and database overhead from decoding and pending saves.
