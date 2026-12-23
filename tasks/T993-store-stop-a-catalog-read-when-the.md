---
id: T993
title: Store — Stop a catalog read when the source changes
status: in-progress
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:27Z
parent: T989
---

## Goal

T989 discarded obsolete results after parsing. Check how to free resources during a read and deliver only results belonging to the current source. Use the existing reader in scratch and the actual T987 matcher.

Keep this independent of the reader packaging, disk index and external artwork choices. No production reader or new grant.

## Done when

- [ ] Replace a source at the same path and timestamp, close the app, and simulate an interrupted read. Verify no late publication, no leftover children or files held open and bounded concurrency.
- [ ] Check the chosen source identity on return, including exact offers and two simultaneous sources. Compare memory use and time with T989 and report the tradeoff.

## Log

- 2026-12-23T19:27Z started
- 2026-12-23T19:27Z Verified the T989 matcher and Kit source reader are byte-identical to 756657790. Found the existing Node executable directly and the prebuilt reader. Testing direct child ownership, slots held through close, and matching on the receiver with the original source object rather than a cloned source.
