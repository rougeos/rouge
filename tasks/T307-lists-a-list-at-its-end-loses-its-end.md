---
id: T307
title: Lists: a list at its end loses its end when width and height change in one step
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-21
updated: 2026-12-23T19:14Z
---

## Goal

Found by the prototype-windows agent (T304, 2026-12-21): in the Messages prototype's thread, a list kept at its end, the last message ends up out of view when the window narrows and shortens in one step (980x640 to 640x420).

A change of the height alone, or of the width alone, keeps it in view. The existing check covers only a change of height.

A list that is at its end stays at its end through any change of its size, in one step or several.

## Done when

- [ ] A check that resizes both ways in one step, seen failing first
- [ ] Landed on main on a run the coordinator has read

## Log

- 2026-12-23T19:12Z assigned: t674-canvas-zoom
- 2026-12-23T19:13Z started
- 2026-12-23T19:14Z First answer under way: is it still there on kit/base-d3 (3818613bc)? A hosted job (gh-51416240199) at scale 1 and 2: the Messages thread at its end through nine changes of the window's size, and the Tasks app started under sway and our compositor, resized as it opens and changed in scale.
