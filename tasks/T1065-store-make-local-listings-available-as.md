---
id: T1065
title: Store — Make local listings available as each source finishes
status: queued
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:40Z
parent: T508
---

## Goal

Connect the current Store inventory to local listings and search. A slow or missing catalog must not hide results from another source. Keep each page and icon associated with the source that supplied its records.

Use an injected reader for now. The package choice in T1003 and keeping an index across launches in T892 are still open.

## Done when

- [ ] Load enabled catalogs with bounded concurrency. Keep a failed or missing source distinct from a successful empty one. Publish complete sources in inventory order without waiting for all sources.
- [ ] Keep the selected offer and search tied to the current inventory. Reject late replies during refresh or after unmount, including a replacement with the same name, path and time. Avoid reads for changes of query or selection alone.
- [ ] Exercise simultaneous sources, failure, cancellation and replacement through the real controller. Check types, structure and Store tests. Verify both Linux targets and land with Kit.
