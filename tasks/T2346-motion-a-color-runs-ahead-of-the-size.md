---
id: T2346
title: Motion: a color runs ahead of the size that moves with it
status: queued
owner: none
area: kit
created: 2026-12-28
updated: 2026-12-28T09:53Z
parent: T1893
---

## Goal

A color that moves with a motion class arrives long before a size or a place that moves with the same class.

Found while the segmented control was built (T1893), on screen frames: with the pill and its letters on the same class, the letters' color is 65 to 86 percent done when the pill's leading edge is at 30 to 45 percent.

The cause is not looked into yet. It is most likely in how the renderer carries a color along the spring, so it holds for every color that moves, not for this control alone.

It is repaired at its root, and no control borrows a slower class to hide it.

## Done when

- [ ] The cause is named, with a check that measures a color and a size that move with the same class and sees them apart on today's build
- [ ] Both are in step within a few points, light and dark, and nothing that was at rest looks different
- [ ] The segmented control's letters keep step with its pill, seen on screen frames
