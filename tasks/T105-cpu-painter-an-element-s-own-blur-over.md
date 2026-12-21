---
id: T105
title: CPU painter: an element's own blur over moving content takes 74 to 160 ms a frame
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T00:10Z
parent: T061
---

## Goal

Measured with the blur patch in (T061, 2026-12-17, remote machine, scale 2):
- a 400 by 300 pt panel that blurs itself costs 74 ms a frame at radius 8 and 160 ms at radius 60 on the CPU painter when what it holds changes every frame;
- a backdrop blur costs 11 to 36 ms. Still content is not affected, and the GPU path is not involved.

Likely cuts, none measured:
- write the blurred buffer back on the painter's threads,
- keep the pyramid between frames,
- re-blur only when the layer's contents change.

Decide first whether it matters: the CPU painter is the fallback and what CI draws with, and animated element blur may simply be left to the GPU.

## Done when

- [ ] A decision, with a measurement: fix it in our fork, or state that animated element blur is for the GPU path only.
- [ ] Checked by the coordinator.
