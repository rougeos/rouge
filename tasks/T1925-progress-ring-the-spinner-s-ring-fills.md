---
id: T1925
title: Progress ring: the spinner's ring fills as work goes on
status: in-progress
owner: t1925-progress-ring
area: kit
created: 2026-12-27
updated: 2026-12-27T13:10Z
parent: T1609
---

## Goal

The standard spinner can also show how far something is.

The owner chose the ring for this reason, 2026-12-27 (T1609): "I like with D that it can also be used as a progress bar that fills over time."

It starts when T1609's spinner is on main.

## Done when

- [ ] The library has a ring that fills from 0 to 1 in the spinner's drawing and sizes, and moves evenly between values
- [ ] It says its value to a screen reader, and the page says when a ring is used and when a bar
- [ ] Going from not knowing how long to knowing it is one movement, without a jump

## Log

- 2026-12-27T13:09Z assigned: t1925-progress-ring
- 2026-12-27T13:09Z Starts now: the owner asked for it on the store's Updates page (T508, 2026-12-27): "Let's have a spinner with progress or something (or new standard spinner supports progress)." The way of drawing is planned first, then a round with the owner.
- 2026-12-27T13:09Z started
- 2026-12-27T13:10Z Read the renderer (pin fe146d9): an icon is a fixed raster, but a canvas stroke can be trimmed by a live value on the drawing thread (El::live_trim), and turned by live_rotation. So no renderer patch is needed; plan sent to kit-coordinator, waiting before code.
- 2026-12-27T13:10Z Plan sent. Waiting for kit-coordinator's answer before code.
