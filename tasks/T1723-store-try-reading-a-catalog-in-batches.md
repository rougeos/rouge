---
id: T1723
title: Store — Try reading a catalog in batches with the system library
status: queued
owner: Store reader agent
area: apps
created: 2026-12-26
updated: 2026-12-26T16:48Z
parent: T1003
---

## Goal

On the published T1721 catalog, AppStream used about 433 MiB for a whole read. The streaming trial needed much less but produced different results. Check whether a small adapter can reuse the system library for individual listings or batches and avoid holding the entire catalog in memory.

Use the same local input and the same Store fields. Keep this independent of decisions about packaging and the signed Store.

## Done when

- [ ] Compare the listings, translations, cached icons and search results with a whole read using the same library. Check that the catalog’s own context is preserved. Report any differences.
- [ ] Measure time and peak reader memory on the same host and compare what reaches SQLite. Check that a failed or cancelled import keeps the previous version. If the API cannot represent this, explain why with a small example.
