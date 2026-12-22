---
id: T509
title: LiveDb can show a rolled-back value to a reader created during a write
status: in-progress
owner: t509-livedb
area: kit
created: 2026-12-22
updated: 2026-12-22T13:44Z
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
- 2026-12-22T13:44Z Cause, from the code: LiveDb.entry runs a new entry's query at once and caches the rows, and inside a write transaction that read sees the transaction's own uncommitted write.
  - A rollback only clears the pending tables and re-runs nothing (right for entries made before the write, whose rows are committed ones), so nothing marks the new entry stale: current() returns the undone rows until the entry is dropped, and a subscription in the same turn keeps it for good.
  - An undone savepoint has the same hole: if the outer transaction then commits without writing the entry's tables, the publish never re-runs it.
  - The same holds for an entry re-run inside a transaction by attach (a late subscription).
- 2026-12-22T13:44Z Fix (agreeing with the coordinator's lean: refusing the read would break creating a query while a write is open, which is legal): LiveDb records every entry whose query runs while a write transaction is open, with the depth of that run.
  - When the transaction fails, each is run again right after the ROLLBACK, in one read transaction as a publish does; its next read is SQLite's, and its readers are told if the rows differ.
  - When a savepoint is undone, those run inside it are run again in the outer transaction and their readers are told when the outer one ends.
  - A re-run that fails at the rollback gives its error and keeps none of the undone rows.
  - A commit only forgets the record: no extra run. All 20 existing tests pass untouched; the 10 new ones pass (30 of 30, Node 26 on the Mac).
- 2026-12-22T13:44Z Signed 15707834 on kit/t509-livedb-rollback ([x86_64] in its message, for both architectures); waiting for the workflow run.
