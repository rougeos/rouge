---
id: T393
title: Live queries with different table dependencies can miss a refresh
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T03:31Z
parent: T392
---

## Goal

Apps needs reliable updates when two controllers read the same view. Spec 10 describes a key containing SQL, parameters and table dependencies. Kit currently leaves dependencies out of the entry, unsubscription and hook keys.

Small case from source review, to reproduce in a check

- Let counts_view return the row count of items. Mount useLiveQuery('SELECT id, n FROM counts_view', [], ['counts_view']) followed by the same query with ['counts_view', 'items'].
- Write an item through LiveDb.run with ['items']. The second subscription declares the dependency but shares the first entry and misses the write.
- This blocks treating a correctly declared live query as the only source of an app screen's state.

## Done when

- [ ] Check the update in either mount order and after changing the dependency list with the same SQL and parameters.
- [ ] Equal queries with the same dependencies still share work and unsubscribing leaves the other live readers intact.
