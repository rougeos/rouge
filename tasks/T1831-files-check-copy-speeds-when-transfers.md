---
id: T1831
title: Files — Check copy speeds when transfers move between windows
status: done
owner: Transfer measurements agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:10Z
parent: T797
---

## Goal

T1785 and T1788 recorded two copies on a busy disk. Use those saved timings to check the existing Files controller while both copies are together, one moves to a separate view, and the views come back together.

Replay offline using the current queue and saved progress where possible. Leave the active design and previous recordings untouched. No guest, service or file operations on a real account.

## Done when

- [x] Compare the full queue, group and individual rates at the same timestamps with the measured trace. Count when a positive rate first appears and when no rate is available. Switching views must neither restart measurement nor count bytes twice.
- [x] Follow a copy reaching finalization and a Stop result alongside an active copy. Confirm the remaining rate, status and byte count. Separate any synthesized inputs from the recorded ones.
- [x] Give Apps a bounded replay and findings against current main. Keep any correction separate until review. No UI changes.

## Log

- 2026-12-26T23:03Z started
- 2026-12-26T23:05Z Located 160 and 175 saved progress reports and 225 periodic readings per trial. The Files meter records a progress time before the queue snapshot time. Replaying the two clocks separately keeps the original rates comparable.
- 2026-12-26T23:06Z Both traces matched every queue observation, 390 and 408, using real SQLite progress in memory. Both had 205 positive summary ticks and 20 unavailable. Stop from the separate 128 MiB row remained pending for nine ticks. Its terminal count was zero, with the peer still copying at 93 MiB.
- 2026-12-26T23:07Z checked: Compare the full queue, group and individual rates at the same timestamps with the measured trace. Count when a positive rate first appears and when no rate is available. Switching views must neither restart measurement nor count bytes twice.
- 2026-12-26T23:07Z checked: Follow a copy reaching finalization and a Stop result alongside an active copy. Confirm the remaining rate, status and byte count. Separate any synthesized inputs from the recorded ones.
- 2026-12-26T23:07Z Two repeat runs gave identical numeric results on 7e66dd620. Moving rows between views kept a single clock and made no writes. A missing rate withheld the sum even with one positive row on 3 and 7 ticks respectively. Two direct queue probes around Stop did not notify views until the next change.
  - The bounded offline replay and measured breakdown are in build/t1831, handed to Apps for review. Window switches were generated. No current disk or display timing was inferred and no correction is proposed.
- 2026-12-26T23:07Z checked: Give Apps a bounded replay and findings against current main. Keep any correction separate until review. No UI changes.
- 2026-12-26T23:10Z I checked both recordings against the originals and repeated the two replays at 7e66dd620. The numbers matched exactly. I also recomputed the first positive readings and the Stop delay directly from the recordings.
  - The first combined speeds on the timer came at 2.118 and 2.123 seconds. Stop settled in 910 ms. The other copy then showed 93 MiB and 5.939 MiB/s.
- 2026-12-26T23:10Z done

## Result

Replayed both recordings with the saved queue and real transfer controller. No change needed for these cases. T797 covers the windows.
