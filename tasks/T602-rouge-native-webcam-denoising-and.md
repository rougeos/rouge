---
id: T602
title: Rouge-native webcam denoising and hardware Center Stage pipeline (inspired by camera-denoise)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:21Z
---

## Goal

Deliver high-quality built-in webcam video with temporal denoising and hardware V4L2 M2M Center Stage framing on Apple Silicon, privileging a clean Rouge-native PipeWire media integration (taking inspiration from aurora-silicon/camera-denoise rather than shipping an unaligned daemon verbatim).

Integrates cleanly with the built-in camera ISP driver, Rouge's camera portal permissions, and the hardware dcp-indicator privacy dot.

## Done when

- [ ] Built-in camera capture verified on bare-metal M1 with dcp-indicator privacy light active
- [ ] Rouge-native PipeWire temporal denoise and V4L2 M2M Center Stage crop/scale pipeline packaged and green in variant=apple CI
- [ ] End-to-end webcam capture and Center Stage verified live on bare-metal M1
