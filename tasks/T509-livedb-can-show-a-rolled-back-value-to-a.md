---
id: T509
title: LiveDb can show a rolled-back value to a reader created during a write
status: in-progress
owner: t509-livedb
area: kit
created: 2026-12-22
updated: 2026-12-22T13:42Z
parent: T495
---

## Goal

Files T495 reproduced a discrepancy in memory. Begin a LiveDb transaction, update a row, create the first live entry reading that row, then throw.

SQLite rolls back, but the new entry still reports the tentative value. This can outlive the current turn when subscribed. Existing readers created before the write behaved correctly.

## Done when

- [ ] A regression check covers first readers created inside a failed transaction, with and without an active subscription.
- [ ] Reject such reads explicitly or make the next synchronous read match SQLite. Preserve the existing commit and deduplication behavior.

## Log

- 2026-12-22T13:38Z started
- 2026-12-22T13:38Z assigned: t509-livedb
- 2026-12-22T13:42Z Reproduced on origin/main (9df0c6ce) with ten new tests in kit/packages/live-query/test/live.test.mjs, before any change to the code: 21 pass, 9 fail.
  - The failing line: not ok 21 - a first reader made inside a transaction that rolls back reads SQLite's value as soon as it ends: the next synchronous read is SQLite's: 'never' !== 'saved'.
  - Also failing on main: the same subscribed inside the transaction (still 'never' after the turn), subscribed after it in the same turn, a component drawn and subscribed inside the transaction (draws 'never'), a reader made inside a nested transaction that is undone while the outer one commits (keeps 'never' for good), and the siblings below.
  - Siblings, failing on main: two readers of one query with different tables (T393), a reader read and let go before the rollback, a second reader joining the entry, a re-read that fails at the rollback (T394: the undone value is shown instead of the error).
  - Passing on main, kept as a guard: a first reader made inside a transaction that commits shows the new value, with one run for the commit and no notification.
