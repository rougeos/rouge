---
id: T1104
title: Store — Reuse display ordering while catalogs arrive
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:21Z
parent: T508
---

## Goal

In T1101 the Store rebuilt the full display order every time another catalog arrived. On an isolated copy compare a stable merge of completed sources against the current sort. Keep original listing objects, query order, language and inventory lifetime. Do not move sorting onto the first user query.

Start with a local comparison on generated catalogs. Review the results before proposing any production change.

## Done when

- [x] Compare the timing of first, last and cumulative publications and queries on the T1101 input sets, alternating baseline and candidate. Count retained rows and storage. Include one and two sources as well as eight, and preordered inputs.
- [x] Show identical listing references and ordering after each arrival across duplicate IDs, equal names, late sources and current inventory replacements. Give a measured recommendation and review tradeoffs.

## Log

- 2026-12-23T23:17Z started
- 2026-12-23T23:17Z The Store sources still match T1101. Comparing the current sort against sorting only incoming rows and merging with the preceding published order. On collator ties use List source order. Query preparation, individual listings and read retirement stay unchanged.
- 2026-12-23T23:18Z The first paired pass measured 47.65 ms full sort and 22.55 ms stable merge on the last of eight large inputs. Preordered input reduced the difference to 26.16 and 19.32. Checking another pass, retained storage, ties and retirement before drawing conclusions.
- 2026-12-23T23:20Z Across 16 alternating pairs per case the merge won every cumulative comparison with four or eight unsorted sources. For 21632 entries, first full and merge were 5.88 and 6.02 ms, last 47.65 and 20.64, sum 209.04 and 106.52. Query medians 1.16 and 1.24. Preordered sums were 117.75 and 91.74. Small catalogs and a single source benefit little.
  - Both retained the same last two display orders while mounted and neither after unmount. Four forced-GC pairs showed 18875 and 18962 KiB extra mounted heap at 21632 entries. No persistent cache.
  - The private candidate passed types and 40 existing tests, 420 order and identity comparisons per trial and 72 additional checks for ties, empty inputs and replacements. Recommend reviewing a merge limited to the current read. Keep full search available without exposing caller-defined prior orders.
- 2026-12-23T23:20Z checked: Compare the timing of first, last and cumulative publications and queries on the T1101 input sets, alternating baseline and candidate. Count retained rows and storage. Include one and two sources as well as eight, and preordered inputs.
- 2026-12-23T23:20Z checked: Show identical listing references and ordering after each arrival across duplicate IDs, equal names, late sources and current inventory replacements. Give a measured recommendation and review tradeoffs.
- 2026-12-23T23:20Z blocked: Waiting for Apps review of the isolated comparison and next step.
- 2026-12-23T23:21Z Verified the archive at 79a8e1b50 and the result hashes. Repeated 40 tests, 144 edge comparisons and 840 reference comparisons. In eight further paired starts, the last of eight sources took 63.29 ms with a full sort and 26.80 ms with the merge. Query medians were 1.58 and 1.86 ms.
  - Keep the ordering internal to one read. The trial’s optional prior order could accept a different inventory and must stay out of the public function.
- 2026-12-23T23:21Z done

## Result

A stable merge reduced cumulative preparation from 209 to 107 ms for eight generated catalogs with 21,632 listings. The trial preserved source order, names and exact listings. It showed little gain with one source. No product code or persistent cache changed.
