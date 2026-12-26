---
id: T1385
title: Store — Prepare each search result once within a catalog reading
status: done
owner: Store agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1382
---

## Goal

T1382 measured repeated work as each source completes. Eight sources of 512 rows caused 18,432 rows of search text to be prepared. Compare preparing each row once within the same inventory read. Preserve source identity and discard the entire calculation when it changes.

Check ordinary and reverse completion order, partial sources, an earlier search kept by another reader, locale changes, accents, ties, and a replacement at the same path and time. No persistent cache.

## Done when

- [x] Compare allocation and time against the original reader across one and many sources. Count normalized rows, and compare every search result and old-reader refusal. Keep a change only if it helps.
- [x] Review any proposed change, check strict types and both hosted Linux targets, and compare with main before landing.

## Log

- 2026-12-24T10:17Z started
- 2026-12-24T10:18Z The trial keeps comparison keys with each completed source inside one catalogSearch. Each publication receives its own order. There is no cross-reading lookup or lifetime change. Added a focused mounted test for an earlier partial result and a language change that alters the lower-case form of I.
- 2026-12-24T10:19Z The first eight-source comparison prepared 4,096 rows versus 18,432. All eight pairs in each direction used less JavaScript thread CPU. On the single-source cold control the median difference was under 0.2 ms. All 46,692 comparisons of ordered arrays and refusals passed. Earlier searches and all 4,096 rows were collectible after inventory replacement.
  - The isolated candidate passed 119 Store tests with types and 130 with T1375b. Repeating the timing and checking retained rows after unmount.
- 2026-12-24T10:20Z The repeat again used less thread CPU in all 32 multi-source pairs. Eight 512-row sources saved a median 13.63 ms forward and 13.92 ms reverse. The one-source cold change was under 0.1 ms. Elapsed time varied on the shared machine.
  - Both versions released the 4,096 old rows after a same-metadata replacement and the 4,096 fresh rows after unmount. The candidate passed all 17 mounted T1382 checks too. Review and replay are in build/t1385. The change stays inside one inventory reading and locale. Both Linux runs remain with the coordinator.
- 2026-12-24T10:20Z checked: Compare allocation and time against the original reader across one and many sources. Count normalized rows, and compare every search result and old-reader refusal. Keep a change only if it helps.
- 2026-12-24T10:23Z Review confirmed the keys belong to a single language and inventory reading. Empty and late batches keep the stable source order. The new French and Turkish test and all prior cases passed on Linux arm64 in T1388. All 46 mounted Store results match the prior candidate exactly.
- 2026-12-24T10:26Z I repeated all 46,692 comparisons. All 32 multi-source pairs used less CPU. The eight-source medians saved 8.36 and 8.39 ms on this run. Replacement and unmount left zero prior rows. Signed e802b3906 for Kit.
- 2026-12-24T10:26Z blocked: Waiting for the next Kit build after 1bd7fb761, results on both Linux targets and comparison with main. Settings requires T1379.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified e802b3906 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Review any proposed change, check strict types and both hosted Linux targets, and compare with main before landing.
- 2026-12-24T12:37Z done

## Result

The Store prepares each catalog search name once per listing so repeated searches can reuse it. Landed in 6f1f9640f.
