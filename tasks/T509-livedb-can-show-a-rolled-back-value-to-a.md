---
id: T509
title: LiveDb can show a rolled-back value to a reader created during a write
status: done
owner: t509-livedb
area: kit
created: 2026-12-22
updated: 2026-12-22T16:58Z
parent: T495
---

## Goal

Files T495 reproduced a discrepancy in memory. Begin a LiveDb transaction, update a row, create the first live entry reading that row, then throw.

SQLite rolls back, but the new entry still reports the tentative value. This can outlive the current turn when subscribed. Existing readers created before the write behaved correctly.

## Done when

- [x] A regression check covers first readers created inside a failed transaction, with and without an active subscription.
- [x] Reject such reads explicitly or make the next synchronous read match SQLite. Preserve the existing commit and deduplication behavior.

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
- 2026-12-22T14:01Z Coordinator's review of 15707834, three points, done in signed 36b8764b (pushed, [x86_64]):
  - The caller of a failed transaction always gets its own error: after a rollback the re-reads and the told readers run in a guard. A reader that throws is reported with console.error and the others are still told; a read transaction that does not end is let go. After a commit a reader that throws still throws to the writer, as publish did before (unchanged).
  - A released savepoint hands its reads to the outer transaction, so a later sibling savepoint that is undone does not re-run them.
  - The comment on a failed re-read says why its rows cannot be saved ones: an entry runs inside a transaction only when made there or re-attached there after its tables were written, and either way its old rows are replaced.
  - Three new tests, each failing on 15707834. 33 of 33 pass on the Mac (Node 26).
  - changes.md entry rewritten: what was seen, nothing to change in an app's code, a query may still be created while a write is open.
- 2026-12-22T14:01Z checked: A regression check covers first readers created inside a failed transaction, with and without an active subscription.
- 2026-12-22T14:02Z Waiting on run 51076562639 (36b8764b), queued since 14:01Z: the coordinator says the organization's jobs get almost no runners since 13:25Z. Reading it every five minutes, no re-run, no push.
- 2026-12-22T15:42Z Still waiting on run 51076562639 (36b8764b): its arm64 jobs were created at 15:10Z and wait for runners (the coordinator's measure: 15 to 20 minutes a job). Next: counts to the coordinator, then merge origin/main, prove the merge on the remote machine, push it once with [skip ci].
- 2026-12-22T15:42Z Waiting on run 51076562639, queued since 14:26Z behind the account's cap on jobs at once (T492); nothing is owed by the agent meanwhile. The coordinator reads the run when it ends and lands from it.
- 2026-12-22T16:25Z Run 51076562639 on 36b8764b read by the coordinator: every job green on arm64 and x86_64, no FAIL and nothing unjudged in the arm64 jobs; the package's tests read in the unit job, the ten of this change among them (a reader made inside a failed transaction, in a nested one, let go and taken back, joined by a second reader, a re-read that fails, a reader that throws, a read transaction that does not end): no failing test. The last commit's guard read by the coordinator: after a rollback the caller always gets the transaction's own error; what a re-read or a reader throws then is reported to the console and the other readers are still told. Landed on main as 1f3eed42 (the list of changes resolved keeping both entries; the package equals the branch).
- 2026-12-22T16:26Z checked: Reject such reads explicitly or make the next synchronous read match SQLite. Preserve the existing commit and deduplication behavior.
- 2026-12-22T16:26Z Run 51076562639 on 36b8764b passed on both architectures. The live-query package's tests in the unit job: 33 of 33 on arm64 and 33 of 33 on x86_64. The coordinator landed it on main as 1f3eed42. My work on T509 is finished; marking it done is the coordinator's.
- 2026-12-22T16:28Z done
- 2026-12-22T16:58Z Main's run 51111452443 is green with its four live-query lines passing (rollback, unrelated, one render, one frame).

## Result

A live query first read inside a transaction that fails, or inside a savepoint that is undone, is run again at once, so its next read is what SQLite holds; the caller of a failed transaction always gets its own error. On main as 1f3eed42, read on run 51076562639 (33 of 33 tests of the package on both architectures). What remains is its own task: a reader that throws after a commit still makes a saved write look failed (T514).
