---
id: T105
title: CPU painter: an element's own blur over moving content takes 74 to 160 ms a frame
status: done
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-23T19:36Z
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

- [x] A decision, with a measurement: fix it in our fork, or state that animated element blur is for the GPU path only.
- [x] Checked by the coordinator.

## Log

- 2026-12-23T19:36Z checked: A decision, with a measurement: fix it in our fork, or state that animated element blur is for the GPU path only.
- 2026-12-23T19:36Z checked: Checked by the coordinator.
- 2026-12-23T19:36Z done
- 2026-12-23T19:36Z Correction of the result above: the software painter does draw an element's own blur, exactly, at the cost measured in the goal. Nothing is left out there.
  - What is decided is only that no work goes into making it cheaper: the standard blur fades are small (2 to 12 points on small elements), and a large panel that blurs itself while it changes is for a graphics card. If one shows up in a real app on the software painter, that is a new task with its own measurement.

## Result

Decided: no work goes into making an element's own blur cheaper on the software painter, which draws it as before, at the cost measured in the goal.

The standard blur fades are small. A large panel that blurs itself while it changes is for a graphics card.
