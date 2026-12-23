---
id: T684
title: Gradients: a full-screen one with several stops costs too much
status: in-progress
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T08:41Z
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
- 2026-12-23T08:36Z Measured before any change: a full-screen gradient's GPU time grows with its stops, and a gradient's pixel costs over twice a flat one's.
  - GPU time one gradient of 2880 by 1800 pixels adds to a frame, at 60 frames a second (median of 5; the frame without it takes 3.1 ms):
  - flat color 1.3 ms; two stops 2.9; three 4.4; four 7.9. Diagonal: 2.7, 4.2, 8.6.
  - The same drawn six deep, for each layer, so that the chip's clock stays high: flat 0.7 ms; two stops 1.7; three 2.3; four 3.6. Diagonal: 1.7, 2.3, 3.5.
  - Spread of the five frames' figures around the median: within 10% in 11 of the 15 cases, up to 19% in the other four. The third part costs more than the second, and I do not know why.
  - The three-stop veil alone costs 4.4 ms here, not the 7 read in T310, which was over the gold scene.
  - Conditions: Apple M5, on mains power, both displays asleep, nobody at the machine, processor load 4 to 20, nice 15. Main's hosted module, off-screen, nothing compiled, 75 runs in shuffled order. The GPU's time is the total macOS keeps per process.
  - Second cause, by reading: flat fills have a fast pipeline of their own; gradients go through the renderer's general one.
- 2026-12-23T08:41Z The design is approved: narrower quads in the vertex shader, the fragment shader untouched. A pipeline for gradients will be a task of its own.
  - Order: the patch, a check on Linux (the GPU painter's gradients against the CPU painter's), one compile on the development Mac, stills old against new byte for byte, then the 75 runs again.
  - Added by the coordinator: a gradient under a transform or an opacity group, and a box thinner than the stretch between two stops.
