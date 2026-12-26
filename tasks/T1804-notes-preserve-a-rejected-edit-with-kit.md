---
id: T1804
title: Notes — Preserve a rejected edit with Kit’s new database locking
status: in-progress
owner: Notes recovery agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:55Z
parent: T1477
---

## Goal

Kit changed the default database lock and how a failed write is reported in 896d324c2. The Notes recovery checks in T1202 and T1477 used earlier versions. Exercise the private editor at 2d1d37c0d against the current package before it reaches an app window.

Use generated libraries in a private archive. Keep one database for the app unless the library actually needs another process. Leave the visible editor and the recovery policy unchanged.

## Done when

- [ ] Reproduce a full database with a pending edit and a second view. Check the last saved text, the unsaved draft and the result of a retry after space returns. Check the final save after a conflicting edit and reopen after closing the database.
- [ ] Compare the real default opening with any intentionally shared case. Separate a fixture that needs adjustment from an app failure. Provide a reproducible check, and a minimal private correction if needed. Do not enable shared opening just to make the test pass.

## Log

- 2026-12-26T21:55Z started
