---
id: T2116
title: Software — Measure small catalog updates while both search views are active
status: in-progress
owner: apps-catalog-restart
area: apps
created: 2026-12-27
updated: 2026-12-27T15:41Z
parent: T2111
---

## Goal

T2066 measured fewer journal writes for small changes. T2106 measured full replacement through the native stream with two readers. Compare the same stream through full replacement and writing only changed rows.

Use generated input. Check when a search entered during a refresh takes effect. Keep the previous complete edition available until the new one is ready.

## Done when

- [ ] Compare both orders on three edits and widespread reordering. Report writes, journal size, time to both readers and search delay with a replay.
- [ ] Check complete ordered results, peer isolation, cancellation, stale revisions and rollback. Identify which measurements need the installed importer in T2069.

## Log

- 2026-12-27T15:40Z started: Following the generated Software stream into both active searches. Comparing a complete replacement and changed rows with the same input and clock.
- 2026-12-27T15:41Z A changed-row writer needs an exact link from each complete revision to its stored rows. I will compare full replacement on the current keys, full replacement with that link and changed rows with the same link. A changed inventory may leave only the peer source visible while the previous edition stays on disk.
