---
id: T1699
title: Live queries — Keep a background update visible when a local write follows
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T15:01Z
parent: T1697
---

## Goal

A Store search can keep showing an old listing after an import. Reproduced on 3bdef68a1 with two LiveDb connections to one generated file on macOS.

1. Subscribe on A to a query on results with watchExternal enabled. The visible name is Édition 1.
2. B commits Édition 2. Before the file event reaches A, A commits a change to a different table.
3. Direct SQL on A sees Édition 2. At 4.3 seconds the live query still shows Édition 1 with no callback. A further external commit to the unrelated table makes the new entry visible.

Local publish records data_version 3 instead of 2 while refreshing only its own tables. The later external check sees the same version. Spec 10 calls out this overlap under T806.

## Done when

- [ ] Cover the two commits in one turn. The subscribed result reflects the external commit without requiring another write. Check a cached query when it next gains a subscriber.
- [ ] Keep unrelated local refreshes selective and preserve the existing transaction, rollback and identity checks. Give T1697 the result for an import during search.
