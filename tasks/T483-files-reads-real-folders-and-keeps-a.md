---
id: T483
title: Files reads real folders and keeps a bounded cache current
status: in-progress
owner: Files cache agent
area: apps
created: 2026-12-22
updated: 2026-12-22T13:28Z
parent: T117
---

## Goal

Build the nonvisual folder reader and watched cache for the first read-only Files window. Compare a cold folder, navigation to a likely child and a new window with cached Home. Test only generated fixtures.

## Done when

- [x] Show every entry and serve a warm listing synchronously. Update after directory changes and bound speculative work.
- [x] Report an isolated measurement, limits and checks, including closing all readers and reopening.

## Log

- 2026-12-22T13:20Z started
- 2026-12-22T13:20Z Agreed on a Home-relative, synchronous snapshot and explicit asynchronous preload API with the app team. Checking watcher lifetime, invalidation and reader-free reopening on generated folders.
- 2026-12-22T13:23Z Five tests passed on generated fixtures, including delayed reads under mutation, rename and replacement, reader-free updates, symlink rejection and rapid hints. Strict TypeScript passed. Checking watch failure and retained-entry limits before the final measurement.
- 2026-12-22T13:23Z Signed commit 60506ff0 on kit/files-cache. Seven fixture tests and strict TypeScript passed on macOS. Caps of three reads, 16 watches and 20,000 retained entries, with full listings while visible. No push or workflow.
  - 100 generated runs, median and p95 in microseconds. Home cold cache with 1,001 entries 471 and 657. First click to ready with 1,000 entries 478 and 951.
  - Preloaded child lookup 0.17 and 0.54. Home lookup and subscription after all readers left 1.00 and 2.38. Filesystem buffers may be warm. No window rendering, Linux path or full integration checked.
- 2026-12-22T13:23Z checked: Show every entry and serve a warm listing synchronously. Update after directory changes and bound speculative work.
- 2026-12-22T13:23Z checked: Report an isolated measurement, limits and checks, including closing all readers and reopening.
- 2026-12-22T13:28Z Continue with the Linux directory reader and watcher checks while the owner considers the window layout. This work uses only generated data.
- 2026-12-22T13:28Z Checking Linux watch behavior with simultaneous warm listings, idle readers and a moved parent on the local test machine.
- 2026-12-22T13:28Z All seven tests passed on Linux. Eight idle watches stayed distinct while descriptors were reused. A new test reproduced stale child content when its watched parent moved and Home was absent from the cache.
