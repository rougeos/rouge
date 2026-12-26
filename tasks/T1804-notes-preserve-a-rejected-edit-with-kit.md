---
id: T1804
title: Notes — Preserve a rejected edit with Kit’s new database locking
status: done
owner: Notes recovery agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:02Z
parent: T1477
---

## Goal

Kit changed the default database lock and how a failed write is reported in 896d324c2. The Notes recovery checks in T1202 and T1477 used earlier versions. Exercise the private editor at 2d1d37c0d against the current package before it reaches an app window.

Use generated libraries in a private archive. Keep one database for the app unless the library actually needs another process. Leave the visible editor and the recovery policy unchanged.

## Done when

- [x] Reproduce a full database with a pending edit and a second view. Check the last saved text, the unsaved draft and the result of a retry after space returns. Check the final save after a conflicting edit and reopen after closing the database.
- [x] Compare the real default opening with any intentionally shared case. Separate a fixture that needs adjustment from an app failure. Provide a reproducible check, and a minimal private correction if needed. Do not enable shared opening just to make the test pass.

## Log

- 2026-12-26T21:55Z started
- 2026-12-26T21:56Z Notes 2d1d37c0d with Kit on main 3f53b1400 passed all 27 original controller checks, strict types and structure under the default lock. The old T1202 and T1477 replay scripts opened the same file directly beside LiveDb. T1694 forbids that, so I will read through the current connection and check durable state after it closes.
- 2026-12-26T21:57Z Each of five disposable SQLite libraries hit the six-page cap three times before retry or teardown. Both mounted views used one default LiveDb. The first editor retained the latest draft and protected Quit before render. The peer and committed text stayed unchanged and no failed write published.
  - Retry and a clean session end each wrote one row when room returned. A peer edit and a synthetic replacement with the same revision both made the final update affect zero rows. A still-full final attempt failed once. New processes confirmed all five selections, revisions, exact contents and integrity after close.
- 2026-12-26T21:57Z checked: Reproduce a full database with a pending edit and a second view. Check the last saved text, the unsaved draft and the result of a retry after space returns. Check the final save after a conflicting edit and reopen after closing the database.
- 2026-12-26T21:58Z In an independent control the default open refused a concurrent process with SQLITE_BUSY (5), then allowed it after close. A different disposable probe explicitly shared between processes worked throughout. Notes keeps the default.
  - Adjusted only a private copy of the disk fixture to inspect through Kit. All 26 disk records exactly match T1477, including deliberate same-process writer contention. Replay with bash build/t1804/replay and one argument among trial, locks, suite or disk. No app fix was needed. An unsaved draft has no separate durable copy after a refusal at session end.
- 2026-12-26T21:58Z checked: Compare the real default opening with any intentionally shared case. Separate a fixture that needs adjustment from an app failure. Provide a reproducible check, and a minimal private correction if needed. Do not enable shared opening just to make the test pass.
- 2026-12-26T22:02Z Coordinator replayed all five full-database cases, both opening modes, 27 controller tests and 26 earlier disk cases under Kit’s current lock. The disk results matched the earlier records exactly. Only the private test reader needed changing.
  - A six-page SQLite limit simulated full storage. A second process could open the default database only after the first closed. The shutdown check called the session callback directly.
- 2026-12-26T22:02Z done

## Result

After space returned, Retry saved the latest edit once. The final save also succeeded when space was available and left a competing edit untouched. All five databases reopened with the expected text.

If the database stays full through the last save, closing loses the in-memory draft and preserves the previous saved text (D543). These tests used the private Notes controller and a simulated session end. No app change was needed.
