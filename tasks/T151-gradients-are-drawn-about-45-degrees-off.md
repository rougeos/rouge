---
id: T151
title: Gradients are drawn about 45 degrees off
status: in-progress
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:11Z
---

## Goal

Found by the shadows agent (T142): a linear gradient is drawn about 45 degrees off. bg-linear-to-b runs from the top end corner to the bottom start corner, bg-linear-to-br runs straight down, bg-linear-to-r leans. The style compiler hands over the right angle (180 for to-b), and no conformance case covers gradients, which is how it went unseen. Probe pictures are under build/t142/grad/ in the main checkout.

## Done when

- [ ] The cause found (the backend's conversion of the angle, or the renderer), with file and line
- [ ] Every direction (to-t, to-tr, to-r, to-br, to-b, to-bl, to-l, to-tl, and an arbitrary angle) draws as CSS defines it, in both painters, in left-to-right and right-to-left where the class is logical
- [ ] Conformance cases for gradients against the reference browser, and a picture check; existing uses of gradients in the components and prototypes looked at before and after, and any that had been tuned by eye to the wrong angle corrected
- [ ] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T06:11Z assigned: look agent
- 2026-12-18T06:11Z started
