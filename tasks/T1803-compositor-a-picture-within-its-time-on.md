---
id: T1803
title: Compositor: a picture within its time on a 5K screen too
status: in-progress
owner: t1729-handovers
area: kit
created: 2026-12-26
updated: 2026-12-26T22:33Z
parent: T1753
---

## Goal

The desktop's own part of a picture is to stay under 4.2 ms in 99 of 100 pictures, also with a 5K screen (the owner's direction of 2026-12-25: 120 pictures a second with headroom, also on a small machine with a 5K screen).

The speed trial with windows drawn on the graphics card (T1753) was read on both real machines on 2026-12-26. One of them keeps the target in every scene. The other does at 2560x1600, or nearly, and misses it at 5120x2880.

Example: three windows that draw all the time, on a 5K screen. The desktop lays them over each other in full, also the parts that another window covers, because the trial's windows do not say which part of them is opaque. Windows of our own apps do say so.

First to find out:

- what our own apps' windows cost, with their opaque content and their glass, instead of the trial's plain ones;
- how much of the time is the card working for the apps at the same moment;
- what the blur's steps cost there, and whether the first of them can start at half the size.

## Done when

- [ ] A page says where a picture's time goes at 5120x2880, from readings of real windows of ours, and ranks the cuts by what each would save
- [ ] The first cuts are built and read on both real machines by turns with the way before
- [ ] The desktop's own part is under 4.2 ms in 99 of 100 pictures at 5120x2880 with three windows and a blur, on both real machines, or the page says what stands in the way

## Log

- 2026-12-26T22:32Z started
- 2026-12-26T22:33Z first page written on kit/t1803-5k (frame-cost.md, last section): where the time goes and the cuts in order, from the trial's windows only. Readings of real windows of ours do not exist yet; a pack for them is proposed to kit-coordinator.
