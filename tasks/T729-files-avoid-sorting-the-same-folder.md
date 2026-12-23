---
id: T729
title: Files — Avoid sorting the same folder twice for Open and Save
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:40Z
parent: T725
---

## Goal

Two requests can receive exactly the same completed folder listing. In T725 each still paid to sort its own rows and build a name index. Compare reusing the ordered result with preparing each separately. Keep the first read synchronous and selection, history, drafts and search private to each view.

Start with identical unfiltered listings and sort order. Use the existing snapshot as the lifetime boundary and measure retained memory. Keep this an isolated experiment until the comparison warrants an app change.

## Done when

- [x] Compare the real Files ordering rules in interleaved trials on the same host. Report actual sorts, time to both listings, cancellation delay, CPU and memory for one and two consumers, cold and warm.
- [x] Check differing sort orders and searches, equal labels, byte keys, replacement, concurrent dialogs, eviction and a closed request. Preserve row identity and the existing first result.
- [x] Identify the smallest worthwhile change with measured gains and costs, or explain why to leave the code as it is. Keep real portal and presentation timings separate.

## Log

- 2026-12-23T10:36Z started: Comparing separate and shared order and index for the same immutable snapshot. Keeping searches private, the first read synchronous and the existing comparator intact. Interleaved generated trials only.
- 2026-12-23T10:38Z Pilot passed for 128 and 12,000 generated files, one and two requests, separate and shared. Both T707 requests received the same FolderSnapshot by identity in every paired case. The trial uses the Files comparator and index expression directly from d67f10f08.
  - Testing one unfiltered result per snapshot through a WeakMap. A different direction or collator replaces that result. Search never reads or populates it. Each request queues cancellation immediately before synchronous ordering, then holds just its displayed result through the memory measurement.
- 2026-12-23T10:39Z Measured 64 fresh processes on macOS arm64 Node 26.15.1, alternating separate and shared preparation. Eight processes per size, mode and viewer count. Each ran a cold trial then a warm trial with new requests. Home was subscribed. First dispatch medians were 0.10–0.42 ms. All 64 two-request pairs received the same snapshot object, which was also reused on reopen.
  - Across 96 individual view preparations per mode, separate preparation sorted 96 times. Sharing had 32 misses and 64 hits. One cold viewer still sorted once. Two cold viewers sorted once between them. All warm views hit.
  - For 12,000 entries, medians in ms with separate then shared preparation. Time runs from queuing Open or Open and Save through indexing. Cancellation is the slower response when queued just before each sort. CPU is the JavaScript thread through completion and cancellation.
  - One cold viewer took 62.06 vs 80.90 to prepare, 37.67 vs 49.58 to cancel, 29.03 vs 29.35 CPU. Warm took 37.36 vs 3.00 to prepare, 33.61 vs 0.17 to cancel, 20.80 vs 1.16 CPU.
  - Two cold viewers took 91.56 vs 59.75 to prepare, 73.60 vs 33.26 to cancel, 48.00 vs 28.76 CPU. Warm took 134.13 vs 1.80 to prepare, 77.82 vs 0.16 to cancel, 40.10 vs 1.39 CPU.
  - Wall times were noisy on this shared host, especially the first single read. Its actual sorting CPU was 22.02 vs 21.71. Treat the avoided sorts and CPU savings as stronger evidence than a specific speedup.
- 2026-12-23T10:39Z For 128 rows, same separate vs shared medians in ms. One cold viewer took 3.75 vs 4.56 to prepare, 0.92 vs 1.12 to cancel and 3.11 vs 3.27 CPU. Warm took 3.02 vs 1.06 to prepare, 0.52 vs 0.16 to cancel and 1.32 vs 0.98 CPU.
  - Two cold viewers took 4.86 vs 6.02 to prepare, 1.97 vs 1.43 to cancel and 3.63 vs 3.85 CPU. Warm took 2.70 vs 1.53 to prepare, 0.48 vs 0.16 to cancel and 2.03 vs 1.28 CPU. No reliable cold improvement on small folders.
  - Heap after collection with two 12,000-row results held was 10.90 vs 10.35 MiB cold, 10.96 vs 10.41 warm. One viewer held about 10.34 cold and 10.38 warm with either approach. The shared order cost an extra 0.55 MiB after releasing all views while the snapshot was still cached, or about 5 KiB at 128 rows. Two cold listings raised resident memory 7.94 vs 5.68 MiB and warm 2.41 vs 0.04 MiB. These are point differences.
- 2026-12-23T10:39Z checked: Compare the real Files ordering rules in interleaved trials on the same host. Report actual sorts, time to both listings, cancellation delay, CPU and memory for one and two consumers, cold and warm.
- 2026-12-23T10:39Z Four runs of 35 exact comparisons passed. The current comparator kept numeric order, folders first, stable equal labels and distinct internal byte keys. Synthetic byte keys were used on macOS. Searches stayed private. Different directions and collators missed. Simultaneous requests kept independent selections and draft. A closed request could not change the survivor.
  - Real same-name replacement produced a fresh snapshot and row. Closing the last request kept the order only as long as the idle snapshot remained cached. After enough unrelated visits evicted it, weak references to both snapshot and index cleared after collection. A revisit missed.
  - Recommend one read-only unfiltered order and name index per successful immutable snapshot, keyed weakly, requiring identical direction and collator. Keep per-view memoization for search and repeated renders. No new folder subscriptions, saved state or change to the first synchronous read. Recheck CPU and retention on Linux and in actual windows. These are controller trials without a portal, presentation, real thumbnails or user data.
- 2026-12-23T10:39Z checked: Check differing sort orders and searches, equal labels, byte keys, replacement, concurrent dialogs, eviction and a closed request. Preserve row identity and the existing first result.
- 2026-12-23T10:39Z checked: Identify the smallest worthwhile change with measured gains and costs, or explain why to leave the code as it is. Keep real portal and presentation timings separate.
- 2026-12-23T10:39Z blocked: Isolated comparison ready for Apps review. No source or design changes.
- 2026-12-23T10:40Z Independently recomputed the 128 observations. All 64 pairs used matching snapshots. Reuse reduced 96 sorts to 32. With 12,000 entries, two cold requests used 28.76 ms of thread CPU instead of 48.00 ms. Two warm requests used 1.39 ms instead of 40.10 ms.
  - An idle snapshot held about 0.55 MiB more. The noisy single cold timings do not establish an improvement there. Assigned T730 to apply this only to matching unfiltered listings and measure the app code on Linux.
- 2026-12-23T10:40Z done

## Result

Reusing one order per listing avoided two thirds of sorts in this generated macOS comparison. Search stayed private and the index was released after eviction. T730 covers the implementation and Linux measurements.
