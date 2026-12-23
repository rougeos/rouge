---
id: T730
title: Files — Reuse the order of an unchanged folder across views
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:44Z
parent: T729
---

## Goal

T729 avoided 64 of 96 sorts by reusing one unfiltered order and its exact-name index per immutable listing. Apply the measured approach to Files. Give Open and Save the same synchronous preparation without sharing searches, navigation, selection or drafts.

Keep the current rendering and locale rules. Retain no snapshot after the cache and the last reader release it. No change to what goes on disk or to the folder cache limits.

## Done when

- [x] Share one unfiltered order for an identical successful snapshot, direction and collator. Exclude pending or failed reads and searches. Preserve stable ordering and exact keys.
- [x] Check the browser and concurrent dialog controllers on generated folders. Cover search, reversed order, replacement, cancellation and cache eviction. Confirm that different choices cannot affect one another.
- [ ] Measure actual sort counts, preparation time and retention using the app code on Linux. Compare single cold reads and warm pairs. Review and land after both architectures pass.

## Log

- 2026-12-23T10:40Z started: Implementing the approved one-result order and index in a local Files branch from T720. Keeping search per view and checking retention and controller behavior with generated inputs.
- 2026-12-23T10:41Z The browser now memoizes a read-only pair of ordered rows and exact-key index per view. Successful unfiltered listings reuse only the last result for the identical snapshot, direction and collator. Searches, pending views and errors bypass the shared result.
  - Typecheck and all 67 applicable earlier macOS tests passed. T728 confirmed its unchanged browser baseline remains independent. Preparing direct behavior checks and an isolated Linux comparison with actual sort counting.
- 2026-12-23T10:42Z All four new checks passed on macOS. The full Files set passed 71 of 83 with 12 platform skips. The generated browser, Open and Save used the identical prepared result, then chose separate search, sort and selection values. Cancelling Open left the Save name intact.
  - Eviction followed by replacing a file with a same-named directory gave a fresh index. Equal labels kept their original order and exact byte keys. A different collator, direction, error or pending read could not draw on a previous result. Linux arm64 tests and timing share a single queued slot with a seven-minute deadline.
- 2026-12-23T10:42Z checked: Share one unfiltered order for an identical successful snapshot, direction and collator. Exclude pending or failed reads and searches. Preserve stable ordering and exact keys.
- 2026-12-23T10:42Z checked: Check the browser and concurrent dialog controllers on generated folders. Cover search, reversed order, replacement, cancellation and cache eviction. Confirm that different choices cannot affect one another.
- 2026-12-23T10:43Z Signed 719a0c0ec on kit/t730-files-order from T720. No merge-tree conflicts against 485a8794c, T711, T713, T715, T716 or current main individually. No changes to the live preview or folder cache.
- 2026-12-23T10:44Z Linux tests and timing are still waiting on the shared local lock after two minutes, with the original deadline of 10:49:33 UTC. T728 reports the baseline was unchanged. No second job.
