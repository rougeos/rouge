---
id: T536
title: The liquid scene after the overlays' design settled: keep it or drop it
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T15:56Z
---

## Goal

The owner settled the overlays' design on 2026-12-22 (T194) and said: "We can remove the other overlay explorations." The overlay that grew out of the black bar with a liquid motion was one of them; its canvas entries are removed.

That exploration is the only user of the renderer's 'liquid' scene (built for T226) and the only fixture of the checks on the drawing-thread binding. Its component, its test app and those checks are kept for now, so the binding stays checked.

To decide: keep the scene in the renderer for a later use, or drop it and give the binding checks a plainer fixture. What each costs in the binary's size and in the checks' time is measured first.

## Done when

- [ ] The scene's size in the binary and its checks' time measured; a recommendation to the coordinator
- [ ] Either the scene is dropped with the binding checked by another fixture, or it is kept with one line in docs/scenes.md saying what uses it

## Log

- 2026-12-22T15:56Z The pictures suite's hand-over check (pill-ends, T347) snapshots the liquid overlay's stills entry by its title: that one canvas entry stays as the check's fixture until this task settles the scene, and goes with it or moves to a fixture that is not in the owner's list.
