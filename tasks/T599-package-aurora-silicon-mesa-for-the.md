---
id: T599
title: Package aurora-silicon/mesa for the Apple Silicon variant (M3-M6 GPUs and Vulkan 1.4)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:21Z
---

## Goal

Package upstream aurora-silicon/mesa from source as a pinned BuildStream element under os/elements/variants/apple/ without patching freedesktop-sdk or moving any generic image cache keys.

Unlocks upstream Honeykrisp Vulkan 1.4 and Asahi fixes on M1/M2 as well as full GPU acceleration for M3 through M6 (including M5 MacBook Air bring-up).

Coordinate with os-coordinator on the cleanest variant overlay mechanism under os/docs/hardware-variant.md.

## Done when

- [ ] Variant BuildStream packaging design agreed with os-coordinator with zero generic cache keys moved
- [ ] os/elements/variants/apple/mesa element pinned by commit, built locally in BuildStream, and green in variant=apple CI
- [ ] Bare-metal M1 verifies OpenGL ES + Honeykrisp Vulkan 1.4 desktop session and GPU smoke tests
