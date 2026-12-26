---
id: T1831
title: Files — Check copy speeds when transfers move between windows
status: queued
owner: Transfer measurements agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:02Z
parent: T797
---

## Goal

T1785 and T1788 recorded two copies on a busy disk. Use those saved timings to check the existing Files controller while both copies are together, one moves to a separate view, and the views come back together.

Replay offline using the current queue and saved progress where possible. Leave the active design and previous recordings untouched. No guest, service or file operations on a real account.

## Done when

- [ ] Compare the full queue, group and individual rates at the same timestamps with the measured trace. Count when a positive rate first appears and when no rate is available. Switching views must neither restart measurement nor count bytes twice.
- [ ] Follow a copy reaching finalization and a Stop result alongside an active copy. Confirm the remaining rate, status and byte count. Separate any synthesized inputs from the recorded ones.
- [ ] Give Apps a bounded replay and findings against current main. Keep any correction separate until review. No UI changes.
