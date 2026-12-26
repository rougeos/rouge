---
id: T608
title: Blur behind windows: real-GPU figures, the read cost, and what the first landing left
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-26T07:42Z
---

## Goal

What the blur behind windows (T530) left to be measured or decided after its first landing, as its two outside readers and the coordinator listed it.

1. The real-GPU figures, from the laptop's trial: a frame with one translucent window at rest and with a window moving behind it; the worst case the check records (32 thin full-width materials, each blurred every frame).

2. The read cost: the caps bound blur jobs and picture memory, not the pixels read. If the real-GPU worst case is bad, a cap on the pixels read a frame, decided each frame like the others (no state).

3. The scratch picture is made again when two materials of different sizes blur in one frame: measure the churn; keep one scratch of the largest size if it costs.

4. The retry's timing at its boundaries (a try that lands on the frame the clients are told): a unit case for each.

5. A second output: one cache and one on/off state serve the one output drawn today. Who owns them with two is decided before a second output is drawn.

Not started: after the app half of T530 is on main and the laptop's figures are in.

## Done when

- [ ] The real-GPU figures are in the README beside the software ones
- [ ] The read cost is either shown to be fine on a real GPU or capped, with its check
- [ ] The scratch's churn measured, and fixed if it costs
- [ ] Unit cases for the retry's boundaries
- [ ] The second output's rule written in the README before a second output is drawn

## Log

- 2026-12-26T07:42Z Point 3 (two materials of different sizes make the scratch picture again in one frame) is now a task of its own, T1587: a reading in a session on a real machine points at it.
