---
id: T361
title: Compositor: windows after a change of scale (back to their place; whole pixels at a fractional scale)
status: in-progress
owner: scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:14Z
---

## Goal

Two things seen when the display scale is changed in a running session (the coordinator's look at the third play image, and T352's result), both of which the owner meets when comparing the two ways of scaling on the image:

- After a change to 1.5 and back to 1, the windows keep the size they were fitted to and all sit at the same corner. A window that was moved or shrunk only to fit a smaller usable area goes back to where and how large it was when the area allows it again.
- At 1.5 in the exact way, two windows side by side can overlap by one pixel: a window's place in points is not a whole number of pixels.

Not in this task: where a new window opens (the placement rule itself), and whether windows already open move when a panel that reserves space appears later; the second is a question for the owner.

## Done when

- [ ] A window fitted to a smaller usable area returns to its earlier place and size when the area allows; one the person moved or resized meanwhile stays where they put it: checks written first and seen to fail on both renderers
- [ ] At a fractional scale a window's place is a whole number of pixels, so two windows placed side by side meet without a gap or an overlap: a check at 1.25, 1.5 and 1.75, seen to fail first
- [ ] Seen on the image at 1.5 and back, by the coordinator

## Log

- 2026-12-21T23:14Z started
