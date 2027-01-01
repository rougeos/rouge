---
id: T2965
title: canvas.switch: the first visit of the examples' Window page is sometimes over 6 frames
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T21:03Z
parent: T2953
---

## Goal

The check of the canvas's switches fails now and then on the first visit of 'Window and toolbar' (T2953, T2940).

Across 549 judged results kept from earlier runs, this first visit is about 39 ms at the median and 80 ms or more in about one of eight. The examples' Dialog and Styling pages show the same two groups.

Ruled out: the page mounts no tabs, menu bar, menu or dialog, so none of their 100 ms timers is in it. The reconciler's 100 ms timer runs only for a tree out of step. Garbage collection is not the cause: in a hosted trial (run 52984526247) 17 of 20 slow first visits had no collection over 8 ms, and the other three had one young-generation pause each.

In that trial all 20 first visits took 125 to 148 ms. React's render was 15 ms and the rest of the JavaScript about 8 ms, so about 100 ms passed after the batch reached the renderer. 700 repeat visits (run 52982347101) never took over 3.3 frames.

Not known: why the trial is always slow and the check mostly fast. The trial's session may differ from the check's. Drawing work done once, such as a shader or pipeline built at first use, is a guess that was not tested.

## Done when

- [ ] Find what takes the time after the batch is applied on a slow first visit (frame log, shader cache cold and warm), and repair it or give the entry its own budget with the reason.

## Log

- 2026-12-31T14:55Z A correction of one figure in the goal: the first visit took 90 ms or more in 69 of the 549 judged results (one in eight), 80 ms or more in 83.
- 2026-12-31T21:03Z Seen once more on main (run 53029019503, arm64): the first visit of 'Window and toolbar' took 6.03 frames against 6; green when repeated.
