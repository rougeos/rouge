---
id: T517
title: CPU painter: a blurred layer inside a stage is redrawn whole on any change (checks, the canvas without a GPU)
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T14:19Z
---

## Goal

Found in T476. On the CPU painter, a layer drawn through a buffer of its own that holds a backdrop blur is redrawn whole, blur included, whenever anything inside it changes: a blinking caret costs 38% of a processor in the canvas's Messages entry, 8.5 ms a frame.

Who pays: a frame drawn inside a stage (the canvas, a test entry) on the CPU painter, so our own checks, the canvas in a machine without a GPU, and possibly an app in a VM. Who does not, as measured: an app's own window (Messages: 0.4 to 0.5% on the CPU painter), and anything drawn on a GPU (1 to 3% through Metal, the same as a caret anywhere).

So this is not a fault a person on real hardware meets; it is the speed of our checks and of the canvas without a GPU. It waits behind the bricks.

The costly path is our own fork commit (the CPU painter drawing a backdrop blur inside a layer). The agent's sketch of the fix: damage tracked inside such a layer, about 200 to 300 lines in the renderer fork.

## Done when

- [ ] Measured first: what share of our check suites' time and of the canvas's idle cost this path is; if small, closed with that number
- [ ] If worth it: the fix as a proposed fork patch with a count of repainted tiles as its check and the picture suite byte-identical
