---
id: T1875
title: Shadows: a drop shadow does not show through its own box
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T00:46Z
---

## Goal

A box's drop shadow is drawn under the whole box. Where the fill is a plain color nobody sees it. Where the fill is only a gradient, or lets light through, the shadow shows inside the box and makes it look dirty.

It was seen on T1870: an unchecked checkbox in a dark selected row turned a muddy brown until it had a plain fill under its gradient.

On the web the shadow is cut out where the box stands, whatever its fill is. Ours should be the same, since the classes have the same names.

### First step

Read where the shadow is drawn in the core and in the renderer, and say which of the two can leave the inside out, and at what cost. Our glass surfaces have their own shadow (T490, T828): they are looked at too.

## Done when

- [ ] A box whose fill is only a gradient, or see-through, shows nothing of its own drop shadow inside its edge, light and dark, seen in pictures before and after
- [ ] The components that have both a shadow and a see-through fill are looked at in pictures, and what changes is said in changes.md
- [ ] What the clipping costs is measured on a page full of such boxes
