---
id: T684
title: Gradients: a full-screen one with several stops costs too much
status: in-progress
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T08:25Z
---

## Goal

A gradient over a whole screen costs 6 to 7 ms of a frame's 16.7 on the development Mac's graphics chip.

Found in the lock screen's gold (T310, 2026-12-23): the dark veil over the scene, a gradient with a middle stop, cost more than the scene itself. By the agent's reading, each part between two stops is drawn as a quad over the whole box, so every pixel is worked on several times.

Any app or wallpaper with a large gradient pays it, and an older laptop pays more.

## Done when

- [ ] Measured on its own: one full-screen gradient with two, three and four stops, on the GPU painter, before and after
- [ ] Each pixel is worked on once, or the reason it cannot be is written down; the pictures do not change

## Log

- 2026-12-23T08:23Z started: Reading how the renderer draws a gradient, then measuring one full-screen gradient alone with two, three and four stops.
- 2026-12-23T08:25Z Cause confirmed by reading the renderer at our pin; not measured yet.
  - A linear gradient of N stops is drawn as N-1 quads, each over the whole box. Outside its own part a quad still computes every pixel, gets zero and blends it.
  - Radial gradients already shrink their inner parts, and the CPU painter already skips the rows outside a part. Only linear gradients on the GPU do not.
  - The measurement needs a real GPU, which only the development Mac has: asked the coordinator.
