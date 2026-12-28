---
id: T892
title: Store — Remember the searchable catalog between launches
status: done
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T16:26Z
parent: T508
---

## Goal

In T889 the Store found Preview among 5,407 sample listings without a request for each app. The first results from both sources took a median 533 ms over six fresh processes. Preparing search text once brought the median query from 2.58 ms to 0.90 ms.

The trial used generated listings and a temporary reader. It did not measure rendering or a shipped catalog. T516 plans read-only access to the source catalogs, so the Store can rebuild the search index locally.

## Choice

Should the Store keep a searchable copy of the catalog between launches?

I recommend a rebuildable SQLite index in the Store’s own cache. It would hold public listing text only. Clearing the cache would rebuild it from the local catalog. It uses extra disk space but stays out of backups.

With memory only, every new process would read the catalog again. In the expanded trial of 12 starts, the median time to have results from both sources was 862 ms before drawing. Most of the time went into the temporary reader.

1. Keep a rebuildable index in the Store cache.
2. Build in memory at each start.

Lean: 1

## Answer

- 2026-12-26T08:55Z wrote: The store, like our other apps, will be built using reactive UI from a SQLite DB. As such, it can use its db to store an index that can be updated in the background from time to time.

## Done when

- [x] Record the decision on reuse across launches. Keep offline browsing, source changes and removal of an old index testable independently.

## Log

- 2026-12-23T15:37Z started
- 2026-12-23T15:37Z asked: Should the Store keep a searchable copy of the catalog between launches? I recommend a rebuildable SQLite index in the Store’s own cache. It would hold public listing text only. A restart could show results right away, and clearing the cache would rebuild it from the local catalog. It would use extra disk space but stay out of backups. With memory only, every new process would read the catalog again. In the sample that took about half a second for both sources, before drawing. (1: Keep a rebuildable index in the Store cache.; 2: Build in memory at each start.)
- 2026-12-23T15:38Z reworded: Should the Store keep a searchable copy of the catalog between launches? I recommend a rebuildable SQLite index in the Store’s own cache. It would hold public listing text only. Clearing the cache would rebuild it from the local catalog. It uses extra disk space but stays out of backups. With memory only, every new process would read the catalog again. In the expanded trial of 12 starts, the median time to have results from both sources was 862 ms before drawing. Most of the time went into the temporary reader. (1: Keep a rebuildable index in the Store cache.; 2: Build in memory at each start.)
- 2026-12-26T08:55Z answered: The store, like our other apps, will be built using reactive UI from a SQLite DB. As such, it can use its db to store an index that can be updated in the background from time to time.
- 2026-12-26T12:34Z D538 keeps a rebuildable index in the Store database. Verify launch offline, failed replacement without losing good rows, disabled or removed sources and rebuilding after deleting the index. T1003 compares the catalog readers.
- 2026-12-26T12:34Z checked: Record the decision on reuse across launches. Keep offline browsing, source changes and removal of an old index testable independently.
- 2026-12-26T12:34Z done
- 2026-12-26T15:56Z In the T1716 generated trial, the active catalog switched to B and back to A during an import. Looking only before and after did not bind the bytes to the mark. Asked OS about reading a fixed catalog and its icons together. This has not been seen in the installed service.
- 2026-12-26T16:26Z T1719 replayed the T1707 contract on 81f7efcfb. Use the latest List to find the named deployment. Hold that folder open through the XML and icon reads and compare its device and inode against the newest path before publishing. An unavailable mark hides saved results from that source only.

## Result

D538 keeps the search index in the Store’s SQLite database. Background refresh, offline search and source removal need verification with the reader selected in T1003.
