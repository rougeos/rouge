---
id: T2042
title: Software — Measure the cost of replacing one catalog among several
status: done
owner: apps-catalog-cost
area: apps
created: 2026-12-27
updated: 2026-12-27T12:09Z
parent: T892
---

## Goal

T2040 kept a complete catalog after a restart. Its writer scans every listing to retire the previous catalog for one source, language and processor. Measure this cost at the catalog sizes seen in T1723.

Compare scanning with deleting by exact key. Use generated data and the existing SQLite schema in ignored scratch. Leave the reader choice and eviction policy open.

## Done when

- [x] Compare the cost for one catalog and several. Check the query plan and separate the cost of finding the right catalog from writing all its listings.
- [x] Keep the other sources and languages unchanged and recover from an interrupted change. Report bounded timings, space and what the importer needs.

## Log

- 2026-12-27T12:05Z started: Comparing scan and exact-key deletion for one and several generated catalogs. Measuring lookup, writes and recovery separately.
- 2026-12-27T12:06Z T1723 had 3,429 selected rows and 3,430 exact builds per language. I will generate the same counts for one and four catalogs and measure recovery of the old key separately from indexed removal.
- 2026-12-27T12:07Z SQLite 3.54.1 scanned the table to delete by JSON fields. Deleting by full catalog key used the existing primary-key index.
  - With four catalogs, median deletion took 6.447 ms by scan and 1.645 ms by key. Replacing all listings took 18.042 and 14.495 ms respectively. I will reverse the starting order for the repeat.
- 2026-12-27T12:07Z Each method was interrupted after deleting the previous catalog and writing 128 of 3,430 builds. Four fresh processes recovered every previous row including rowids and passed SQLite integrity checks.
  - The similarly named source, French Canadian catalog and arm64 catalog retained all 10,290 rows. Closed files occupied 2,117,632 bytes for one slot and 8,593,408 for four.
- 2026-12-27T12:08Z After the pilot, repeated both orders with four timed writes per method in each. Median total milliseconds for one catalog were 14.39 and 14.73 by scan, 12.31 and 12.75 by key.
  - For four catalogs, totals were 19.43 and 16.69 by scan, 14.73 and 14.26 by key. Read-only sums took 2.02 and 2.17 by scan, 0.18 and 0.23 by key.
  - Median insertion alone took 6.63 to 7.21 by scan and 8.37 to 8.71 by key with four catalogs. These warm local measurements exclude preparation and active readers.
- 2026-12-27T12:08Z checked: Compare the cost for one catalog and several. Check the query plan and separate the cost of finding the right catalog from writing all its listings.
- 2026-12-27T12:09Z Read both measurement orders and the trial source. I repeated the generated run. Four catalogs gave a median 19.44 ms to replace one by scan and 16.35 ms by indexed key. SQLite first had to find the old keys on restart, which took 0.73 to 0.84 ms.
  - After each interrupted change I saw the original rows, the untouched peers and a clean integrity check. These timings exclude parsing, service access and search readers.
- 2026-12-27T12:09Z Both orders passed eight fresh opens in total. A separate rollback recovered the original rows after finding and removing two marks for one slot. The largest sampled WAL was 4,507,312 bytes.
  - A serialized importer can rebuild all committed keys per source, processor and language from DISTINCT catalog on restart. First lookup after opening four catalogs took 0.66 to 0.71 ms.
  - Recheck the source and request, replace in one transaction and remember the new key only after commit. Reload on uncertain outcomes. Reader and retention choices remain open.
  - Replay with python3 -B build/t2042/replay and repeat with --reverse. The ignored trial notes and logs include samples. Generated data only. No installed or visual checks.
- 2026-12-27T12:09Z checked: Keep the other sources and languages unchanged and recover from an interrupted change. Report bounded timings, space and what the importer needs.
- 2026-12-27T12:09Z done

## Result

With four generated catalogs the two runs took 14.26 and 14.73 ms by full key against 16.69 and 19.43 ms by scan. The existing index supported exact deletion. Eight interruptions preserved all prior listings and every neighboring catalog.

A single publisher can rebuild the set of keys at startup and update it after a successful commit. Check that choice with the actual reader and active searches before adopting it. The timing excludes catalog preparation and the installed service.
