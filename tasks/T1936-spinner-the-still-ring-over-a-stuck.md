---
id: T1936
title: Spinner: the still ring over a stuck window fades with Reduce Motion on
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T03:19Z
parent: T1609
---

## Goal

While a window does not answer, the compositor draws a turning ring over it. With Reduce Motion on, the ring stands still, and it appears and goes at once.

It should fade in and out in its place, as our other signs do with Reduce Motion on (kit/docs/motion.md: fades of at most 180 ms).

Found while the standard spinner was made (T1609).

## Done when

- [ ] With Reduce Motion on, the ring over a window that does not answer fades in and out in its place, and does not turn
- [ ] A check sees the fade, and sees no turning
