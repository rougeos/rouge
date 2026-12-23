---
id: T490
title: A box's shadow shows through its own translucent fill
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T13:26Z
---

## Goal

Found by the painter agent while changing the light window shadow (T155), 2026-12-22: a box's outer shadow is also painted under the box, and shows through when the box's own fill is translucent.

In the pictures, the inside of a translucent sidebar changed by up to 2 levels over about 80% of its area when only the window's shadow changed; an opaque sidebar's inside changed by 0. The agent's reading, not checked in the renderer: the shadow is drawn as a whole blurred shape and the box on top of it. A web browser clips an outer shadow to outside the box.

It predates T155. It matters wherever a material has a shadow: a translucent window in the canvas, a menu, a popover, a panel. Each is darker than its material says, by its own shadow's opacity under it (about 0.42 for the selected light window).

## Done when

- [ ] Reproduced in the smallest case: a translucent box with a shadow over a flat color, the inside measured with and without the shadow; said whether it is the renderer or our painting of the shadow.
- [ ] How much each of our surfaces with a material and a shadow is off today (menu, popover, window in the canvas, the overlays), as numbers, light and dark.
- [ ] A fix that clips an outer shadow to outside its box, at no measurable cost a frame, or the reason it cannot be done; the pictures that change listed, and put to the owner as a design change if any surface visibly changes (they have looked at these materials as they are).
