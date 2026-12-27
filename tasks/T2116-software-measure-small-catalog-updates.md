---
id: T2116
title: Software — Measure small catalog updates while both search views are active
status: done
owner: apps-catalog-restart
area: apps
created: 2026-12-27
updated: 2026-12-27T15:49Z
parent: T2111
---

## Goal

T2066 measured fewer journal writes for small changes. T2106 measured full replacement through the native stream with two readers. Compare the same stream through full replacement and writing only changed rows.

Use generated input. Check when a search entered during a refresh takes effect. Keep the previous complete edition available until the new one is ready.

## Done when

- [x] Compare both orders on three edits and widespread reordering. Report writes, journal size, time to both readers and search delay with a replay.
- [x] Check complete ordered results, peer isolation, cancellation, stale revisions and rollback. Identify which measurements need the installed importer in T2069.

## Log

- 2026-12-27T15:40Z started: Following the generated Software stream into both active searches. Comparing a complete replacement and changed rows with the same input and clock.
- 2026-12-27T15:41Z A changed-row writer needs an exact link from each complete revision to its stored rows. I will compare full replacement on the current keys, full replacement with that link and changed rows with the same link. A changed inventory may leave only the peer source visible while the previous edition stays on disk.
- 2026-12-27T15:43Z Added two input timings. One search narrows during the first 128 records and another is due a millisecond into publication. The replay checks the second connection during the write, injected rollback, canceled stream and late completion.
- 2026-12-27T15:44Z The pilot kept the full ordered data identical across all three writers. Canceling after 128 records stopped the helper. A forced failure left row identities, payloads and publication counts unchanged. Adding a complete walk through the paged search before recording both orders.
- 2026-12-27T15:45Z Both orders passed, with the same complete result sequence in all six processes. Three edits reduced the journal from 1,907,592 to 49,472 bytes. A 3,000-position shift needed 3,003 row writes and about 1.22 MB.
  - The fastest method changed with process order. I will alternate writes inside one process on the same revision layout to distinguish the write cost from scheduling differences.
- 2026-12-27T15:46Z Alternating methods on one revision layout gave six pairs per input timing and edit pattern. With input due during publication, changing three rows reached both readers 12.2 ms sooner by paired median. Reordering 3,000 positions took 8.5 ms longer.
  - Search took effect 10.7 ms sooner for three edits and 7.1 ms later for the long move, by paired median. One search went 42.6 ms the other way for three edits. The scheduling variation precludes a timing target.
- 2026-12-27T15:48Z checked: Compare both orders on three edits and widespread reordering. Report writes, journal size, time to both readers and search delay with a replay.
- 2026-12-27T15:48Z The saved replay verifies all four editions across seven processes, including every search page and the unaffected source. The last complete edition remains stored while a changed revision is pending. Only matching sources remain visible.
  - T2069 still needs both signed Linux installations, service access, actual catalog content, memory limits, exit and restart, and display timing. Replay the saved samples with python3 -B build/t2116/summary.py. See build/t2116/README.md for fresh commands and timing limits.
- 2026-12-27T15:48Z checked: Check complete ordered results, peer isolation, cancellation, stale revisions and rollback. Identify which measurements need the installed importer in T2069.
- 2026-12-27T15:49Z I reproduced the saved summary and computed the paired medians directly from 120 updates and seven safety runs. The same-schema comparison used six paired measurements for each change and input timing.
  - The two orders used 1,907,592 bytes for a full rewrite with the original key and 49,472 for a three-row change with a separate revision. In the interleaved control the two writers shared a schema. With input due during publication the journal was 1,656,272 versus 45,352 bytes for three edits and 1,656,272 versus 1,211,312 for a long move.
- 2026-12-27T15:49Z done

## Result

Three changes reduced write volume and reached both headless readers 12.2 ms sooner at the paired median with a search due during publication. A long move touched 3,003 rows and reached them 8.5 ms later. Treat disk savings as the reliable gain. Timing varied by input and run order.

All writers agreed on complete listings and retained the previous edition on failure. The modified storage layout was private. T2069 still covers the installed service and readers.
