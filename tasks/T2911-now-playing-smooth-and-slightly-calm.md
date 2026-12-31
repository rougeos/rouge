---
id: T2911
title: Now playing: smooth and slightly calm down the live visualizer
status: in-progress
owner: t2911-visualizer
area: kit
created: 2026-12-31
updated: 2026-12-31T09:39Z
parent: T1614
---

## Goal

Tune the live Now Playing audio visualizer based on the owner's first real-music test on the M1 Air (Image 34): it works, but feels a little too sensitive and jumpy.

Owner, 2026-12-31 (M1 Air on Image 34):

Visualizer appears to be working. It's maybe a little too sensitive. We could get update frequency down slightly and smooth the in between perhaps?

Today (T1614) the helper emits ~23 Hz readings and the bar steps directly to each reading without smoothing, with a 30 dB auto-ranged window. Lower the reading/update rate slightly (e.g., ~10-15 Hz), add smooth interpolation between readings, and dial down sensitivity slightly — let the owner compare options in a quick Open Preview if helpful.

## Done when

- [ ] Lower the visualizer's reading update frequency slightly, smooth transitions between readings, and reduce excessive sensitivity while keeping beat response crisp.
- [ ] Verify CPU/frame cost stays low and land on main with checks on both architectures.

## Log

- 2026-12-31T09:36Z assigned: t2911-visualizer
- 2026-12-31T09:39Z started
- 2026-12-31T09:39Z Design round on kit/t2911-visualizer: a canvas that compares today's bars with two smoother, calmer ones on the same generated music, with the cost of each measured.
