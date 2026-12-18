---
id: T168
title: Windows: the edge lines part in the middle of a rounded corner
status: in-progress
owner: corners agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:23Z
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
- 2026-12-18T07:23Z Cause found (renderer). Rune draws a box's outer shadows on circular corners even when the box has continuous ones (runtime/paint/shadow.rs, 'shadows keep circular corners'): the dark mode outline (spread 1, no blur) is a ring between a circle of radius 18 and one of 19 around the grown box, while the window's fill, clip and 0.5 pt hairline follow the continuous curve (superellipse, reach 22.5). Along the corner's normal the visible outline is, at curve parameter 0/22.5/45/67.5/90 deg: 1.00/0.86/0.46/0.86/1.00 pt analytically; measured on the software painter at scale 3 and on the Mac GPU picture at scale 8 the same (about 3 of 8 device px at 45 deg). Near the ends of the arc (where the circle is still straight) the ring stands off the fill by up to 0.13 pt. The hairline and the card's ring are on the continuous curve on both painters (same instance as the fill). Blurred layers are also circular (analytic Gaussian shader is circular only); their offset from the curve is at most 0.54 pt under a blur of 2 pt or more. Fix: crisp shadows take the box's own corner shape, grown by the spread (radius r+spread, continuous): within 3% of a true offset at every point. Building the module against the patched fork in the build machine now.
