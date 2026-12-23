---
id: T1063
title: Store — Keep a listing and its local icon together through catalog replacement
status: done
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:40Z
parent: T508
---

## Goal

T1036 handles an inventory change once the Store learns about it. T807 replaces the whole catalog folder. Check whether the old listing can receive a different picture when that folder changes before the Store gets a new inventory.

Use generated catalogs and local icons in isolation. Keep packaging, design and any permanent cache separate.

## Done when

- [x] Replace a generated directory between reading its catalog and opening an icon, during decoding and before publication. Keep a second source active. Exercise missing data and a replacement at the same path and timestamp.
- [x] Compare current behavior with a bounded way to keep each read consistent. Measure the added work for one page. Check cancellation, handles and image releases. Identify what the real service or packaging must supply.

## Log

- 2026-12-23T21:35Z started
- 2026-12-23T21:36Z T1036 retires old jobs once source identity changes, but the icon reader itself is supplied by the caller. T807 reports a path and second-resolution timestamp. Comparing an ordinary path lookup with an open directory and a final identity check before any new List.
- 2026-12-23T21:37Z An atomic directory exchange with identical path, timestamp and List fields let the unguarded old listing show the new PNG before open. During decode and before return, its open file still produced old pixels. The bounded comparison withheld images in all three windows. An exchange after the final check can still leave the earlier matching pair visible.
- 2026-12-23T21:39Z The same path checked before and after opening still mixed pixels when the tree was exchanged and restored between checks. Reading the icon relative to the directory held from the catalog read preserved the correct version.
  - Ten alternating Linux arm64 rounds for 24 icons gave 122.69 ms median by path and 115.56 ms pinned. Serial file checks without decoding took 2.96 and 3.00 ms. Guarding added 48 identity checks and kept three handles per source. Four cancellations settled, 563 images released, 567 helpers ended and descriptor count returned to 22.
- 2026-12-23T21:39Z checked: Replace a generated directory between reading its catalog and opening an icon, during decoding and before publication. Keep a second source active. Exercise missing data and a replacement at the same path and timestamp.
- 2026-12-23T21:39Z checked: Compare current behavior with a bounded way to keep each read consistent. Measure the added work for one page. Check cancellation, handles and image releases. Identify what the real service or packaging must supply.
- 2026-12-23T21:39Z blocked: Waiting for Apps review of the isolated directory exchange and the signed package read requirements.
- 2026-12-23T21:40Z unblocked: Verified the source against 0658efee2, all recorded hashes, replacement and restoration cases, descriptor counts and image releases. Recorded the installed read requirement in T516 and T508.
- 2026-12-23T21:40Z done

## Result

The generated catalog exchange reproduced new art with old text. Holding the directory for both reads kept the pair consistent even when the path changed back. A later replacement still needs inventory refresh to retire a visible old pair.

All 567 helpers exited and 563 decoded images were released. The signed package, service and parser were outside this trial.
