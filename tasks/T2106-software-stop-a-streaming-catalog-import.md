---
id: T2106
title: Software — Stop a streaming catalog import before it replaces search results
status: done
owner: apps-catalog-restart
area: apps
created: 2026-12-27
updated: 2026-12-27T15:20Z
parent: T2069
---

## Goal

Connect the T2070 native reader to a private trial of the app’s catalog importer. Search must keep using the last complete listings if the import stops after its first batch.

Use generated catalogs with the same source and a new revision, plus an unrelated source. Measure the importer with the real stream. The signed install and system service remain in T2069.

## Done when

- [x] Stop a running read from the importer. Check helper exit, no partial publication or delayed replacement, and a subsequent complete refresh with a working search.
- [x] Report the listing count, peak memory and stage times on generated input. Identify the actual parser, storage and search code exercised and the remaining installed checks. Provide a replay.

## Log

- 2026-12-27T15:13Z started: Testing cancellation after the first batch of a generated catalog. Checking stored revisions separately from what a matching or changed source can show.
- 2026-12-27T15:14Z Located the T2070 release reader and confirmed its launch contract. Preparing two search readers and generated catalogs. Local testing waits for normal memory pressure.
- 2026-12-27T15:15Z Prepared 3,429 generated apps, one alternate build and a separate source. The replay uses the same SQLite database across fresh processes and measures the app and reader separately.
- 2026-12-27T15:17Z The importer now passes its cancellation signal directly to the reader. Output stays provisional through the final count, end of pipe and process exit. Two readers check names, summaries and selection.
- 2026-12-27T15:18Z At normal memory pressure the first replay passed all three starts. Canceling after 128 records ended the reader with SIGKILL. The importer waited for close and confirmed the process was gone. Neither view updated.
  - The stored catalog survived restart. A matching List returned 3,430 results across sources. A changed or disputed List returned just the peer. A truncated stream delivered 3,430 provisional records and published none.
- 2026-12-27T15:18Z checked: Stop a running read from the importer. Check helper exit, no partial publication or delayed replacement, and a subsequent complete refresh with a working search.
- 2026-12-27T15:19Z Three repeat runs on arm64 macOS shared one import between two readers. A completed older result was refused before and after the newer one. Both readers updated once. A matching restart launched no helper.
  - For 3,429 apps and one alternate build, median replacement took 22.0 ms. The stream took 5.8 ms, matching 4.0 ms, writes 7.2 ms and commit with live queries 4.7 ms. A later term took 1.2 ms.
  - The headless process grew from 99.0 MiB to 102.6 MiB through the replacement. The reader sampled at 2.2 MiB. Median cancellation to closure took 0.41 ms.
- 2026-12-27T15:20Z Independent replay with the native reader and two search views passed. After cancellation at 128 records the child was gone in 1.1 ms. The old index survived. With new marks only the unaffected source was visible.
  - A complete replacement reached the two views in 28.8 ms on this run. Each updated once. Neither restart nor typing triggered another read when the index matched.
- 2026-12-27T15:20Z The offline replay uses the T2070 reader at 9bfb635d2, current listing matcher, test writer, SQLite index and search hooks. Replay with python3 -B build/t2106/replay in the prepared checkout.
  - Generated inventory answers and a temporary publication controller stand in for the installed integration. T2069 still needs the signed package, catalog access, both Linux targets and helper shutdown on app exit.
- 2026-12-27T15:20Z checked: Report the listing count, peak memory and stage times on generated input. Identify the actual parser, storage and search code exercised and the remaining installed checks. Provide a replay.
- 2026-12-27T15:20Z done

## Result

Cancellation stopped the reader and preserved the complete catalog. Both search views showed data only for matching sources. A damaged stream could produce every listing and still fail the final check.

Three generated trials on macOS took a median 22 ms to replace 3,430 builds. The helper sampled near 2.2 MiB. The signed Linux checks, service integration and exit behavior remain in T2069.
