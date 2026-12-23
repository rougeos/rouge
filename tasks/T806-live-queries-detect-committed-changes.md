---
id: T806
title: Live queries — Detect committed changes while a second writer stays open
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T12:21Z
parent: T497
---

## Goal

T497 observed an external SQLite commit with data_version advancing from 2 to 3. On macOS the WAL directory watch did not signal for 1,005 ms while the other process kept its connection open. Closing the writer refreshed the view at 1,256 ms. Two connections in one process stayed stale for at least 2,027 ms.

## Done when

- [ ] Reproduce with generated data and check other supported platforms. Preserve the synchronous in-process update path and shared reads.
- [ ] Agree how to recover missed events while a reader is subscribed. Keep idle cost bounded and stop monitoring after the last reader leaves.
