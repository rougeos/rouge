---
id: T168
title: Windows: the edge lines part in the middle of a rounded corner
status: in-progress
owner: corners agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:16Z
---

## Goal

The owner, 2026-12-18: "Windows have a rounded corner problem. Zoom on one and take screenshots to see the problem. The multiple borders collapse in the middle of the circle." Seen by the coordinator in the Mac GPU renderer's pictures, magnified: along the straight edges the window's light hairline and the dark outline outside it (dark) run side by side at an even width; around the corner they do not follow the same curve, so in the middle of the arc the dark outline swells to several times its width and the light hairline thins and dims (in light, the hairline thins in the middle of the arc too).

## Done when

- [ ] The cause named with numbers: which of the window's layers (the frame's fill and clip, its hairline ring, the shadow's outline and its blurred layers, the content card's ring) is drawn on which curve at a continuous corner, on the software painter and on the GPU painter, and where they part
- [ ] Every layer of a window's edge follows one family of curves: at any point of the corner each line is as wide as on the straight edge and as far from the next, at scale 1, 2 and 3, in light and dark, active and inactive; the same holds for the content card and for any other component that stacks a ring or an outline on a continuous corner (found by looking, listed)
- [ ] A check that measures the widths of the lines along the corner's arc against the straight edge, so it cannot come back; magnified before and after pictures at scale 2 and 8
- [ ] The workflow run read by the coordinator; landed on main; a window's corner looked at magnified from the Mac's GPU renderer

## Log

- 2026-12-18T07:16Z started
