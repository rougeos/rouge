---
id: T1385
title: Store — Prepare each search result once within a catalog reading
status: in-progress
owner: Store agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:18Z
parent: T1382
---

## Goal

T1382 measured repeated work as each source completes. Eight sources of 512 rows caused 18,432 rows of search text to be prepared. Compare preparing each row once within the same inventory read. Preserve source identity and discard the entire calculation when it changes.

Check ordinary and reverse completion order, partial sources, an earlier search kept by another reader, locale changes, accents, ties, and a replacement at the same path and time. No persistent cache.

## Done when

- [ ] Compare allocation and time against the original reader across one and many sources. Count normalized rows, and compare every search result and old-reader refusal. Keep a change only if it helps.
- [ ] Review any proposed change, check strict types and both hosted Linux targets, and compare with main before landing.

## Log

- 2026-12-24T10:17Z started
- 2026-12-24T10:18Z The trial keeps comparison keys with each completed source inside one catalogSearch. Each publication receives its own order. There is no cross-reading lookup or lifetime change. Added a focused mounted test for an earlier partial result and a language change that alters the lower-case form of I.
