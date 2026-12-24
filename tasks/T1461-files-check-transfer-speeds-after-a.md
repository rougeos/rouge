---
id: T1461
title: Files — Check transfer speeds after a pause in window updates
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:08Z
parent: T797
---

## Goal

The queue and its readers can stop repainting for several seconds while an operation continues. Check the first rate someone sees after coming back, including a long stall followed by a short burst. Use the landed reader with a controlled clock.

## Done when

- [ ] Replay delayed reader ticks and continuing producer reports separately. Compare the first rate on return, after a stall and during recovery with a byte and time ledger. Compare all transfers with a single transfer and exclude finished work.
- [ ] Use generated nonvisual observations only. Document any misleading rate with a minimal replay and distinguish it from the deliberate sampling interval. Do not change a preview or start a guest.

## Log

- 2026-12-24T13:07Z started
- 2026-12-24T13:08Z T1020 covers normal shared clocks, closing and revealing hidden groups and a stall ending in one last write. T1447 finished before the first tick. Neither compares independent clock and producer gaps against a byte ledger.
  - Kit’s ordinary reporter polls every 100 ms and suppresses repeated counts. I will distinguish gaps with no evidence from pairs of changed counts that establish a minimum recent byte total.
