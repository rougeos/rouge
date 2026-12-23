---
id: T602
title: Rouge-native webcam denoising and hardware Center Stage pipeline (inspired by camera-denoise)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:24Z
---

## Goal

Deliver high-quality built-in webcam video with temporal denoising and hardware V4L2 M2M Center Stage framing on Apple Silicon, privileging a clean Rouge-native PipeWire media integration (taking inspiration from aurora-silicon/camera-denoise rather than shipping an unaligned daemon verbatim).

Integrates cleanly with the built-in camera ISP driver, Rouge's camera portal permissions, and the hardware dcp-indicator privacy dot.

## Done when

- [ ] Built-in camera capture verified on bare-metal M1 with dcp-indicator privacy light active
- [ ] Rouge-native PipeWire temporal denoise and V4L2 M2M Center Stage crop/scale pipeline packaged and green in variant=apple CI
- [ ] End-to-end webcam capture and Center Stage verified live on bare-metal M1

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
