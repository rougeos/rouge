---
id: T483
title: Files reads real folders and keeps a bounded cache current
status: in-progress
owner: Files cache agent
area: apps
created: 2026-12-22
updated: 2026-12-22T13:23Z
parent: T117
---

## Goal

Build the nonvisual folder reader and watched cache for the first read-only Files window. Compare a cold folder, navigation to a likely child and a new window with cached Home. Test only generated fixtures.

## Done when

- [ ] Show every entry and serve a warm listing synchronously. Update after directory changes and bound speculative work.
- [ ] Report an isolated measurement, limits and checks, including closing all readers and reopening.

## Log

- 2026-12-22T13:20Z started
- 2026-12-22T13:20Z Agreed on a Home-relative, synchronous snapshot and explicit asynchronous preload API with the app team. Checking watcher lifetime, invalidation and reader-free reopening on generated folders.
- 2026-12-22T13:23Z Five tests passed on generated fixtures, including delayed reads under mutation, rename and replacement, reader-free updates, symlink rejection and rapid hints. Strict TypeScript passed. Checking watch failure and retained-entry limits before the final measurement.
