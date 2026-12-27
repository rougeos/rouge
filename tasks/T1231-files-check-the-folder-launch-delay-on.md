---
id: T1231
title: Files — Check the folder launch delay on Linux
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:49Z
parent: T1227
---

## Goal

In T1227, closing a folder watcher on the Mac sometimes took longer than reading the folder. Compare the same actual Files launch calls on Linux before deciding whether the target OS needs a change.

Keep the 500 ms Kit wait and existing validation unchanged. Use generated data, existing binaries and a single bounded local run.

## Done when

- [x] Repeat the 12,000 and 48,000 entry cases on a guest filesystem. Distinguish a Linux filesystem from a mapped host folder. Check the final browser state and give comparable readings for waiting, listing, sorting and releasing watches.
- [x] Report which size reached the time limit, whether a watcher dominated, how cache hits affected the result, and what to address first. Keep compositor focus separate.

## Log

- 2026-12-24T04:43Z started
- 2026-12-24T04:46Z Reusing the strict live T1227 instrumentation on b9d9fdca1. A private Linux tmpfs will hold the generated tree and SQLite databases. I will verify the tmpfs type inside the process and map pinned Linux directory descriptors back to the fixture names for timing.
- 2026-12-24T04:47Z One guest run on verified Linux arm64 tmpfs passed all 48 launch, row and SQLite checks. Neither size crossed 500 ms. Worst host response 71.78 ms, including 67.52 ms waiting. Cumulative watcher close time never exceeded 0.070 ms per request.
  - Small after 12,000 entries fell from 18.31 ms to 0.64 ms on return. At 48,000 entries the cache evicted both folders between uses. The first large request in a pair spent a median 11.55 ms reading and 40.46 ms ordering and indexing. Measure that work on target storage before any change. The Mac watch cost did not reproduce.
  - The host did not draw windows or exercise focus. Replay in build/t1231/README.md and verified observations in guest.log.
- 2026-12-24T04:47Z checked: Repeat the 12,000 and 48,000 entry cases on a guest filesystem. Distinguish a Linux filesystem from a mapped host folder. Check the final browser state and give comparable readings for waiting, listing, sorting and releasing watches.
- 2026-12-24T04:47Z checked: Report which size reached the time limit, whether a watcher dominated, how cache hits affected the result, and what to address first. Keep compositor focus separate.
- 2026-12-24T04:47Z blocked: Awaiting Apps coordinator review of the bounded guest measurements.
- 2026-12-24T04:49Z unblocked
- 2026-12-24T04:49Z Regenerated the timing table from all 48 guest records and matched it byte for byte. The slowest reply took 71.78 ms. The 48,000-entry directory required fresh ordering and indexing on return, but releasing watches took at most 0.070 ms per request.
- 2026-12-24T04:49Z done

## Result

All 48 Linux arm64 requests named the correct browser and folder within 72 ms. A small folder behind 12,000 entries took a median 18.31 ms on the first visit and 0.64 ms when cached. The 48,000-entry case exceeded the cache budget and spent most of its time ordering and indexing.

The comparison used a Linux memory filesystem and a recording host. It does not measure cold storage, compositor focus or drawing. There is no evidence here to change Linux watcher handling or the timeout.
