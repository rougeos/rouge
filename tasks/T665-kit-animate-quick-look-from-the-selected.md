---
id: T665
title: Kit — Animate Quick Look from the selected row and back
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T06:56Z
parent: T650
---

## Goal

The owner, 2026-12-23 UTC, in T650

“It should be animated, like on mac.”

In the focused Files sample, Space or the eye button opens a picture from the selected row. The transition should start at that row and close back to the current selection. The list remains visible.

Table exposes row keys but no drawing location or reference for a row or icon. The usual matched animation expects the source to leave. Files can use the standard appear and exit motion temporarily while Kit reviews the missing capability.

## Done when

- [ ] Provide the Files agent with the smallest supported way to animate from a visible file icon or row while that row remains mounted. Cover scrolling and a changed selection.
- [ ] Coordinate the look through T650. Check dismissal, a missing or offscreen source, and reduced motion after design approval.

## Log

- 2026-12-23T06:56Z assigned: coordinator
