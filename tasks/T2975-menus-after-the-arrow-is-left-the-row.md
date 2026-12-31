---
id: T2975
title: Menus: after the arrow is left, the row under the pointer is highlighted late now and then
status: in-progress
owner: t1543-late-highlight
area: kit
created: 2026-12-31
updated: 2026-12-31T21:03Z
parent: T1543
---

## Goal

In a menu longer than its room, resting on the arrow scrolls the rows. When the pointer then goes to the middle, the scroll stops and the row under it is highlighted.

Twice in the last days the check found the picture still changing 0.8 to 1.3 seconds after the pointer had left (long.surface.rest-top-and-leave, x86_64, runs 52987322341 and 53029019503).

What changed was exactly one row high, at the place where the pointer rests. So the rows stood still, and it is the highlight that came late, or moved.

## Done when

- [ ] How long the highlight takes after the pointer has left the arrow is measured, as the median and the worst of many tries, and why it is late when it is
- [ ] If a person can see it, it is repaired, with a check that is red without the repair; else the check judges the rows alone

## Log

- 2026-12-31T20:36Z started
- 2026-12-31T20:36Z Measuring on hosted runners: the one step, many times, a picture every 50 ms after the pointer has left the arrow; surface and window, x86_64 and arm64, with and without load.
- 2026-12-31T21:03Z First figures, 150 tries each, surface path: the highlight is final 0.05 s (median) after the pointer has left on arm64, 0.35 s on arm64 under load, and 0.40 s on x86_64 with 95th percentile 1.45 s and worst 2.05 s. The highlight also goes out for about 0.3 s while the list moves to its whole row. Traced runs are going.
