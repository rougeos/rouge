---
id: T2066
title: Software — Compare updating changed listings with replacing a catalog
status: done
owner: apps-catalog-delta
area: apps
created: 2026-12-27
updated: 2026-12-27T13:21Z
parent: T1003
---

## Goal

The owner asked in T1003 on 27 December 2026, “Can we request only what changed and not read the whole thing every time?”

Measure local SQLite work separately from reading AppStream. Use a small reproducible offline trial with the catalog size and keys from T2042. Check whether comparing every entry saves time or writes for a small change.

## Done when

- [x] Compare skipping an unchanged catalog, replacing a changed catalog and applying a small difference. Include the comparison cost and a measure of writes.
- [x] Check insertion, editing, removal, a canceled update and separation of sources. Explain how to preserve the source and catalog marks on results.

## Log

- 2026-12-27T13:18Z started: Checking the T2042 listing keys and local SQLite trial before measuring a small change.
- 2026-12-27T13:19Z The current primary key repeats both marks on every build. Even a change to the catalog mark alone changes all 3,430 keys.
  - I will compare indexed replacement with a scratch table that stores the full key once per source name, processor and language. I will also check the cost of shifting the listing order.
- 2026-12-27T13:20Z First run passed. Comparing all 3,430 resolved rows took 2.29 ms. With one edit and a new listing taking the removed listing’s place, the entire update took 2.47 ms against 9.48 ms for full replacement.
  - A separate reader saw the prior rows before commit. A canceled change survived reopening with the old marks and listings. The three other catalogs were unchanged. Repeating in reverse order.
- 2026-12-27T13:20Z Both orders passed on arm64 macOS with SQLite 3.54.1. Checking an unchanged full key took about 0.003–0.005 ms, read no listings and wrote no log frames.
  - For the same-position change, all comparisons took 2.29–2.56 ms. The whole update took 2.47–2.81 ms and changed three listings and one revision row. Median WAL was 49,472 bytes.
  - Full replacement took 9.48–11.54 ms, deleting and inserting 3,430 rows each. Median WAL was 2,245,432 bytes.
  - Moving the insertion 3,000 places away changed 3,000 extra positions. That took 8.85–10.78 ms and 1,425,552 WAL bytes, near a full replacement at 9.90–11.21 ms.
  - The ranges are medians from two runs with six timed transactions per case. Warm generated data only. WAL excludes checkpoints. Both methods start with prepared listings and exclude XML, service calls and UI.
- 2026-12-27T13:20Z checked: Compare skipping an unchanged catalog, replacing a changed catalog and applying a small difference. Include the comparison cost and a measure of writes.
- 2026-12-27T13:20Z The trial kept the full catalog key on one committed row per source name, processor and language. Look up search results and exact builds through that full key, including both marks and the preferred branch.
  - Publish listings and the key together. Recheck the request and supplier before publishing. Reject stale results and presses. A changed source must get a fresh complete import.
  - Both layouts passed rollback, integrity and second-connection checks. All 10,290 peer rows kept their values and rowids. Queries rejected the old key after commit, another supplier and a different branch.
  - Replay locally with python3 -B build/t2066/replay and repeat with --reverse. The trial keeps incoming listings in memory, pages through old ones in batches of 128 and makes no change to the app.
- 2026-12-27T13:20Z checked: Check insertion, editing, removal, a canceled update and separation of sources. Explain how to preserve the source and catalog marks on results.
- 2026-12-27T13:21Z The coordinator replayed the reversed order. With 3,430 generated builds, the median small change took 2.61 ms and full replacement took 10.59 ms. Cancel, reopen, a second connection and 10,290 peer rows passed.
- 2026-12-27T13:21Z done

## Result

In 60fa64fc3 the trial and coordinator replay showed that an unchanged revision needs no listing reads or writes. For three differences among 3,430 prepared listings, median journal writes fell from 2.25 MB to 49 KB. Shifting 3,000 positions raised them to 1.43 MB.
These are warm generated SQLite results. The app still needs a bounded importer and installed checks.
