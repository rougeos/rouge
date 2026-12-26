---
id: T1461
title: Files — Check transfer speeds after a pause in window updates
status: done
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:12Z
parent: T797
---

## Goal

The queue and its readers can stop repainting for several seconds while an operation continues. Check the first rate someone sees after coming back, including a long stall followed by a short burst. Use the landed reader with a controlled clock.

## Done when

- [x] Replay delayed reader ticks and continuing producer reports separately. Compare the first rate on return, after a stall and during recovery with a byte and time ledger. Compare all transfers with a single transfer and exclude finished work.
- [x] Use generated nonvisual observations only. Document any misleading rate with a minimal replay and distinguish it from the deliberate sampling interval. Do not change a preview or start a guest.

## Log

- 2026-12-24T13:07Z started
- 2026-12-24T13:08Z T1020 covers normal shared clocks, closing and revealing hidden groups and a stall ending in one last write. T1447 finished before the first tick. Neither compares independent clock and producer gaps against a byte ledger.
  - Kit’s ordinary reporter polls every 100 ms and suppresses repeated counts. I will distinguish gaps with no evidence from pairs of changed counts that establish a minimum recent byte total.
- 2026-12-24T13:09Z Four cumulative counts reproduced a gap in the two-second estimate. Reports of 0, 1000, 1001 and 2001 bytes at 0, 1000, 11000 and 11099 ms give 99.12 B/s. The last two reports alone establish at least 500 B/s. Moving only the last report 1 ms later gives 500.095 B/s.
  - The last two counts in the first example share a 100 ms bucket. Its first count is discarded. The 99 ms interval is generated. This has been reported before any source change.
- 2026-12-24T13:11Z Six scenarios and 800 alignment samples replayed deterministically. Continued reports and a remount both produced 5,000 B/s. A stalled A and active B produced 4,000 B/s. After full silence a render could still show cached 5,000 until the first tick, which immediately produced zero.
  - The impossible 99.12 B/s estimate reached single, grouped and combined views with both regular and delayed clock ticks. Exactly 1 of 100 integer alignments failed at 99 ms, 50 at 50 ms and none at 100 ms or longer. Finished rows contributed nothing. T1462 tracks the correction. Replay is in build/t1461.
- 2026-12-24T13:11Z checked: Replay delayed reader ticks and continuing producer reports separately. Compare the first rate on return, after a stall and during recovery with a byte and time ledger. Compare all transfers with a single transfer and exclude finished work.
- 2026-12-24T13:11Z checked: Use generated nonvisual observations only. Document any misleading rate with a minimal replay and distinguish it from the deliberate sampling interval. Do not change a preview or start a guest.
- 2026-12-24T13:11Z blocked: Ready for Apps review of the controlled gap measurements and four-report reproduction.
- 2026-12-24T13:12Z unblocked
- 2026-12-24T13:12Z done

## Result

Replayed the 800 alignments and six controller cases exactly. With a 99 ms gap, one alignment discarded the first post-stall count. The apparent rate fell to 99 B/s despite at least 500 B/s of measured progress. T1462 covers the correction.
