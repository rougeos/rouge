---
id: T551
title: Pictures on macOS: two checks fail at scale 2 that pass on Linux
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T17:23Z
---

## Goal

Two picture checks fail on the Mac's renderer at scale 2 and pass on Linux, found while proving the overlays round (T194), 2026-12-22. Neither comes from that change.

1. The entry 'Desktop: now playing in the black bar, every state (compare)': the label of the still item's button (199 by 22 pt) is 0.49 pt off center vertically, in light and dark.

2. The entry 'Desktop: lock screen, the scene in each person's color (compare)', dark: the password field's focus ring is uneven, 0.78 / 1.16 / 0.84 / 1.67 on its four sides.

The question: is it the Mac's text metrics and rounding at scale 2 (then the checks' bounds on the Mac are argued and set), or a fault in how our renderer places text and rings on macOS (then it is fixed)? The Mac is a development platform for the framework, not the product, so this waits behind the desktop's bricks.

## Done when

- [ ] The cause of each of the two failures named, from a measurement on the Mac's off-screen renderer
- [ ] Either a fix, or the Mac's bounds argued in the check, so that the prototypes' picture checks pass on the Mac
