---
id: T393
title: Live queries with different table dependencies can miss a refresh
status: done
owner: live-query agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:05Z
parent: T392
---

## Goal

Apps needs reliable updates when two controllers read the same view. Spec 10 describes a key containing SQL, parameters and table dependencies. Kit currently leaves dependencies out of the entry, unsubscription and hook keys.

Small case from source review, to reproduce in a check

- Let counts_view return the row count of items. Mount useLiveQuery('SELECT id, n FROM counts_view', [], ['counts_view']) followed by the same query with ['counts_view', 'items'].
- Write an item through LiveDb.run with ['items']. The second subscription declares the dependency but shares the first entry and misses the write.
- This blocks treating a correctly declared live query as the only source of an app screen's state.

## Done when

- [x] Check the update in either mount order and after changing the dependency list with the same SQL and parameters.
- [x] Equal queries with the same dependencies still share work and unsubscribing leaves the other live readers intact.

## Log

- 2026-12-22T03:32Z assigned: live-query agent
- 2026-12-22T03:32Z started
- 2026-12-22T03:32Z Read against the source by the coordinator: confirmed. The entry's key is the SQL and the parameters only, so a second reader of the same query with a longer list of tables shares the first reader's entry and its shorter list. Given to an agent with T394, ahead of work that only makes a brick better, since the apps' screens will be built on live queries.
- 2026-12-22T03:39Z Plan: the key is SQL, parameters and the tables (sorted, duplicates removed) in the entry, the cleanup and the hook; the hook subscribes to the entry it rendered, so a new list of tables re-subscribes. A cleanup removes an entry only if it is still the one under its key.
- 2026-12-22T03:46Z Tests seen to fail on main's code (remote machine, commit c1e646e0):
  - narrow then wide: the reader that named items missed the write (0, expected 1); wide then narrow: the narrow reader shared the wide entry.
  - a mounted reader whose list of tables changed kept its old subscription.
  - two unsubscriptions of one entry: the second cleanup deleted a newer entry of the same key.
  - two queries of one table with different columns replaced each other's cached rows on every run (identity lost).
- 2026-12-22T03:55Z checked: Check the update in either mount order and after changing the dependency list with the same SQL and parameters.
- 2026-12-22T03:55Z checked: Equal queries with the same dependencies still share work and unsubscribing leaves the other live readers intact.
- 2026-12-22T04:40Z Run 50970907845 of the kit workflow on 28ac4130: green on every arm64 job (x86_64 and macOS not needed by the change). In it: live-query's 17 unit tests in npm test, and the live-query part's 4 PASS in behaviour-3. The branch's head 679fae77 adds only the bench script, [skip ci]. Done on my side; for the coordinator to read and land.
- 2026-12-22T04:43Z Weak points that both our layer and the reference app's share, larger than these tasks:
  - each publish tests every entry against the changed tables (entries times tables); an index from table to entries would make it cost what it re-runs.
  - the cache of rows by id is never trimmed: a deleted row's object stays.
  - table dependencies are named by hand; a view hides the tables it reads (T393's counts_view). A check in development of the tables a statement really reads would catch a missing one.
  - a nested transaction that throws, is caught by the outer one, and the outer commits: the inner's partial writes are committed. The reference app does the same (it reuses the outer transaction, with no savepoint).
  - a bigint parameter makes the key's JSON.stringify throw (on main too).
- 2026-12-22T05:04Z Run 50974460153 of the kit workflow on 613aabf6 (main merged at that time): green on every arm64 job. Shard jobs: behaviour-1 12m32s, -2 10m52s, -3 10m49s. For the coordinator to land.
- 2026-12-22T05:05Z done

## Result

A live query's key now names its tables with its SQL and parameters, so two readers that name different tables no longer share work or miss a write, and rows are cached by table, column set and id. Each fault had a test that failed on main first. On main at 2744505b, read by the coordinator on run 50974460153.
