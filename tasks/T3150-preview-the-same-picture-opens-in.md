---
id: T3150
title: Preview: the same picture opens in windows of two sizes
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T23:57Z
parent: T103
---

## Goal

A picture opened from Files should have a window that fits it, the same each time.

On image 43 (x86_64, virtual machine) a picture of 300 × 200 was opened six times, with Preview quit or closed between:

- 920 × 620, three times, once of them after Preview had been opened empty
- 500 × 320, three times

Steps: double-click the picture in Files, Control-Q, and again (run 53217390252; seen before in 53215727520).

From reading the source, not shown yet: 500 × 320 is the size that fits the picture, and 920 × 620 is taken when the picture's size is known only after the window has opened. To look at first: `isWaitingForSize` and `initialContentSize` in `apps/preview/src/preview.tsx`.

## Done when

- [ ] The same picture opens in a window of the same size every time, from Files, after Quit and after Preview was opened empty
- [ ] A check opens one picture several times and compares the sizes; it fails without the repair
- [ ] Seen on an installed image
