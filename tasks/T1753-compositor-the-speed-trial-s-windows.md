---
id: T1753
title: Compositor: the speed trial's windows draw on the graphics card, as apps do
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T18:45Z
parent: T1729
---

## Goal

The trial of the desktop's drawing speed on a real machine opens windows of its own. They hand over their pictures in ordinary memory, and the compositor copies each one as it draws.

Our apps, and most others, draw on the graphics card and hand over a buffer there: nothing is copied. So at 5120x2880 the trial's six windows measure the copying, and say little of the goal of 120 pictures a second there.

Found with T1729's reading.

## Done when

- [ ] The trial's windows can hand over buffers made on the card, and the report says which kind was used
- [ ] Read on both real machines at 2560x1600 and at 5120x2880, with and without a blur
