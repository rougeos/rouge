---
id: T1462
title: Files — Keep the first transfer reading after a stall
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:12Z
parent: T797
---

## Goal

T1461 reproduced a rate of 99 B/s after at least 1,000 bytes arrived in a two-second window. Two closely spaced reports discarded evidence of the restart. Keep that evidence when compacting samples.

## Done when

- [ ] Cover the old failure at 99 ms and adjacent times in the same and neighboring sampling intervals. Preserve the startup baseline, idle decay, reporting limits, renames, cancellation, aggregate rate and bounded memory.
- [ ] Check the landed meter and queue through the existing tests and the independent replay. Submit the minimal nonvisual patch for review and verify it on both Linux architectures before landing.

## Log

- 2026-12-24T13:11Z started
- 2026-12-24T13:12Z Using kit/t1462-files-speed from origin/main at 819a9d8d8. The queue, meter and reader are identical to T1461. I will run a new regression against that baseline first, then retain the first and last timed sample per interval and check the memory bound separately.
