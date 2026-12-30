---
id: T2745
title: Menu bar: the pressed shapes of neighboring icons do not overlap
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T09:43Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "The pressed state of icons in the menu bar overlap, they need to be spaced by their pressed state size."

Each item's pressed shape reaches 8 points into the space of its neighbor on either side (desktop/apps/shell-menubar/src/statusItem.tsx).

## Done when

- [ ] No two pressed or open shapes in the bar overlap or touch, the icons of store apps and the clock with them, at scales 1, 1.5 and 2
- [ ] The bar still fits the M1 laptop's screen beside its notch, with every icon there
- [ ] The owner has seen it

## Log

- 2026-12-30T07:18Z started
- 2026-12-30T07:18Z Built on kit/t2745-pressed: each item's room is its pressed shape, 4 pt of bar between status items, 2 pt between titles. The status is 76 pt narrower with everything on (695.5 to 619.5). Canvas entry 'Menu bar: pressed shapes (T2745)'. Seen: with many app icons the status already runs into what plays in the middle, before and after.
- 2026-12-30T09:43Z Taken over by a new agent: the work on the branch was read against this task's list. Scales 1 and 1.5 and the fit beside the notch on the laptop itself are not checked by eye.
