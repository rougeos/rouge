---
id: T298
title: Sidebar scroll fade: pictures of the scroll bar at the very top and the very bottom, to measure
status: in-progress
owner: scroll bar pictures agent
area: kit
created: 2026-12-21
updated: 2026-12-21T05:24Z
---

## Goal

The owner, 2026-12-21:

"Also, the new scrollfade options look 90% good. I just still don't like the scrollbar end state. Can you take screenshots with the scrollbar all the way to the top and all the way to the bottom so that I can measure and decide?"

So: pictures of the sidebar with the scroll fade (the entries 'Sidebar: scroll fade (compare)' and '... scrolled to the end'), with the scroll bar showing, at rest at the very top and at the very bottom, exact to the pixel so that the owner can measure on them.

For each: the opaque and the translucent sidebar, light and dark, at scale 2, from our renderer in a real window (the bar only shows after a scroll, so a still picture of the entry does not have it).

With them, the numbers read from the same frames: the thumb's top and bottom against the content panel's top and bottom, against the first and last row, and against the window's edge and corner.

Nothing is changed in the look by this task: it is pictures and measurements for the owner's decision.

## Done when

- [ ] Pictures at the top and at the bottom, light and dark, opaque and translucent, with the bar showing, in a folder the owner can open
- [ ] A table of the measured distances beside them
- [ ] The owner has looked and said what the end state should be

## Log

- 2026-12-21T05:18Z started
- 2026-12-21T05:21Z Method: the agent canvas (headless sway, our software painter) in the workflow's container on the remote build machine, on main.
  - The entry opened, the stage at scale 2 (then 1), light and dark.
  - Each sidebar list moved away and then to offset 0 or to its maximum through the inspect interface's scroll (as fade.edges does), which shows the bar; the window pictured 0.12 s later from the renderer, again a moment later, and once more after the bar has gone (to find the thumb by difference).
- 2026-12-21T05:24Z First pictures read on the remote build machine (main at 180d000bc5): the thumb in each picture is black at alpha 0.50 over the sidebar (the token's full strength), and two pictures 0.07 s apart are identical in the bar's strip, so it is not mid-fade.
  - At each end, a further scroll past it leaves every row where it was: the list is truly at offset 0 or at its maximum.
