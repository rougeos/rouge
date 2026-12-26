---
id: T1699
title: Live queries — Keep a background update visible when a local write follows
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T16:56Z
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

## Log

- 2026-12-26T15:12Z started
- 2026-12-26T15:12Z Repaired on kit/t1694-full-disk, with T1694: a refresh after a write of our own reads the version that other connections' commits move, and took one that came just before for seen. It now runs every query again when the version moved, and only the written tables' when it did not.
  - Tests: the two commits in one turn, a query that nobody reads at that moment, and that an unrelated write alone runs nothing. Each seen red with its fault put back.
- 2026-12-26T15:15Z Apps reproduced the original sequence on f5f574499. The listing updated during the unrelated local publish and the subscriber received one callback. It was still current after 4.3 seconds. With Kit’s default opening mode the same-process Store worker also passed the 17 lifecycle checks and all six source-change cases.
- 2026-12-26T16:56Z done

## Result

On main in 896d324c2. A commit of another connection is no longer missed when a write of the app's own comes right after it, also for a query that nobody reads at that moment. A write that touches other tables still runs nothing more. Apps replayed its own sequence and found it right.
