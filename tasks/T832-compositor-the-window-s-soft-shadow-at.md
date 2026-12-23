---
id: T832
title: Compositor: the window's soft shadow at the design's full strength
status: queued
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-23T13:28Z
---

## Goal

The soft shadow our compositor draws under a window is weaker than the one the owner settled in the canvas (T155).

The shadow's picture is cast by a small box and stretched to the window's size, so it loses strength. By a model, the selected window had about half of the design's strength under its lower edge; T622's corner fix brings it to about 70%.

The real desktop should show what the canvas shows, light and dark, at every scale.

## Done when

- [ ] Measured on pictures: the strength beside and under a window, ours against the design's values, for the selected and the other windows, light and dark
- [ ] The two agree within a stated bound, and a check holds it
- [ ] The cost of a frame is measured before and after
