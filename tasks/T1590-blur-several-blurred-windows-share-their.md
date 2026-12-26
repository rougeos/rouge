---
id: T1590
title: Blur: several blurred windows share their steps
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T08:10Z
parent: T1566
---

## Goal

Several blurred windows in one picture are worked out one after the other today, each with its own set of steps on the graphics card.

Read on the two real machines with T1587's trial: on one of them a further blurred window costs nearly as much as the first, also when all of them together cover the same pixels. So there it is the number of steps that costs, not the pixels.

To look at: one working picture that holds the areas of all blurs that do not depend on each other, so that a frame takes the steps of one blur however many windows there are.

This follows T1587, and matters for the owner's bar of 2026-12-25: a blur at 120 pictures a second without the kept picture.

## Done when

- [ ] Blurs of one pass that do not depend on each other are worked out in the same steps; one that lies over another still sees it blurred, as today
- [ ] The picture is the same as before in every kind the blur's own check draws, still and moving, at each screen edge
- [ ] Counted: the steps a frame takes with one, two and three blurred windows, before and after; memory at rest and at the most
- [ ] Read on both real machines, by turns with the old way, before it is called a gain
