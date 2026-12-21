---
id: T307
title: Lists: a list at its end loses its end when width and height change in one step
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-21T06:25Z
---

## Goal

Found by the prototype-windows agent (T304, 2026-12-21): in the Messages prototype's thread, a list kept at its end, the last message ends up out of view when the window narrows and shortens in one step (980x640 to 640x420).

A change of the height alone, or of the width alone, keeps it in view. The existing check covers only a change of height.

A list that is at its end stays at its end through any change of its size, in one step or several.

## Done when

- [ ] A check that resizes both ways in one step, seen failing first
- [ ] Landed on main on a run the coordinator has read
