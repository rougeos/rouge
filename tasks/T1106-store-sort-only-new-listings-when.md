---
id: T1106
title: Store — Sort only new listings when another catalog becomes available
status: queued
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:21Z
parent: T508
---

## Goal

T1104 measured 209 ms of cumulative preparation with eight generated catalogs and 107 ms with an incremental merge. Reuse display order inside one live catalog read. Preserve the first source behavior, query ranking, source order for ties, exact listing identities and retirement on replacement.

Keep the prior order private to this read. Avoid storing extra snapshots, keeping a cache across reads or adding an unchecked ordering argument to prepareSearch.

## Done when

- [ ] Compare each published display order and text query with a complete preparation. Include out-of-order completion, ties, failed and empty sources, replacements and late responses. Verify that an earlier search result keeps its original order.
- [ ] Repeat the multi-source measurement, check the one-source path and review memory. Run Store tests, scoped types and structure checks, then review the patch.
- [ ] Verify with Kit on arm64 and x86_64 and land the signed change on main. Keep the live catalog reader and page in their existing tasks.
