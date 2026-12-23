---
id: T599
title: Package aurora-silicon/mesa for the Apple Silicon variant (M3-M6 GPUs and Vulkan 1.4)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T13:33Z
---

## Goal

Package upstream aurora-silicon/mesa from source as a pinned BuildStream element under os/elements/variants/apple/ without patching freedesktop-sdk or moving any generic image cache keys.

Unlocks upstream Honeykrisp Vulkan 1.4 and Asahi fixes on M1/M2 as well as full GPU acceleration for M3 through M6 (including M5 MacBook Air bring-up).

Coordinate with os-coordinator on the cleanest variant overlay mechanism under os/docs/hardware-variant.md.

## Done when

- [ ] Variant BuildStream packaging design agreed with os-coordinator with zero generic cache keys moved
- [ ] os/elements/variants/apple/mesa element pinned by commit, built locally in BuildStream, and green in variant=apple CI
- [ ] Bare-metal M1 verifies OpenGL ES + Honeykrisp Vulkan 1.4 desktop session and GPU smoke tests

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T03:24Z os-coordinator #3503 guidance:
  - freedesktop-sdk 26.08.6 already ships Mesa 26.2.8 with asahi Gallium, asahi Vulkan (Honeykrisp), and rusticl on aarch64.
  - Step 1 before any packaging: record GL/Vulkan renderer on M1 with stock 26.2.8, measure exact feature/patch delta vs aurora-silicon/mesa (e.g. M3-M6 / G15-G16 / Vulkan 1.4), and run bst show to list every runtime dependent of extensions/mesa/mesa.bst.
  - If a variant Mesa is justified, follow the kernel conditional pattern in rouge/system.bst + variants/apple/mesa.bst (vendored patches over 26.2.8 if small, org fork with tag if large) and coordinate the Flatpak GL runtime extension seam with os-coordinator.
- 2026-12-23T03:30Z Measured Mesa 26.2.8 (fdsdk 26.08.6) vs aurora-silicon/mesa (aurora-27.0.0-beta3 / aurora-wip):
  - Stock Mesa 26.2.8 already exposes Honeykrisp Vulkan 1.4 on M1/M2 (G13/G14, 241 files in src/asahi), but has zero support for M3 (G15), M4 (G16), M5 (G17), or M6 (G18), Borealis Vulkan ray-tracing/cooperative-matrix extensions, or drm/aurora v2/v3 zero-copy ring UAPI.
  - aurora-silicon/mesa (27.0.0-devel base, aurora-27.0.0-beta3 = ede6b1ff5d, aurora-wip = 57eba03a17) has 1,935 files / 61.5 MB in src/aurora + src/gallium/drivers/aurora — far too large to vendor as patches over 26.2.8; requires a pinned git source (or org fork with tag if carrying any Rouge patches).
  - bst show on oci/test/stack.bst confirmed freedesktop-sdk.bst:vm/mesa-default.bst is the ONLY runtime dependent of extensions/mesa/mesa.bst (zero overlap risk, zero generic cache keys moved). All fdsdk 26.08.6 build deps (meson 1.12.1, libdrm 2.4.134, llvm 22.1.8, bindgen 0.73.2, cbindgen 0.29.4, vulkan-sdk 1.4.357.0) satisfy aurora-silicon/mesa.
  - Next: record stock 26.2.8 GL/Vulkan renderer on M1 at next boot, and align Flatpak GL extension + variant Mesa swap with os-coordinator.
- 2026-12-23T03:31Z OS coordinator: read in freedesktop-sdk's own element at the base's pin (26.08.6): the image's Mesa is 26.2.8 and builds, on aarch64, the gallium and Vulkan drivers for Apple's GPUs and OpenCL through them. The Mac coordinator measured that the two first chip generations work on it and that only the image's Mesa element depends on it at run time. So nothing is packaged now: the first step is the renderer recorded on the laptop, in a session and in one sandboxed app. A replaced Mesa for the newer generations is a proposal to the owner with its costs (a repository of ours for a 61 MB diff, a replaced part of the base, a cold build per pin, the same Mesa as an extension for sandboxed apps), when such a machine is a target that can be tested
- 2026-12-23T03:31Z os-coordinator #3519 alignment:
  - M1/M2 already run on stock fdsdk Mesa 26.2.8 (Honeykrisp Vulkan 1.4 included). Step 1 is recording the live GL and Vulkan renderer on M1 (both in session and in one sandboxed Flatpak app).
  - Packaging aurora-silicon/mesa (61.5 MB diff -> new org repo, variant seam + variant-check update, cold Mesa build per pin, plus Flatpak GL extension for sandboxed apps) stays gated on an explicit owner proposal naming those costs once an M3-M6 machine is a testable target.
- 2026-12-23T05:34Z Recorded live stock Mesa 26.2.8 renderer on bare-metal M1 (J313, cee5fa24, 7.4.0-rouge-apple):
  - Compositor (EGL/GLES): 'OpenGL ES on Apple M1 (G13G B1) (GPU)', dmabuf=true, 2560x1600 @ 1.75x.
  - Kit/Rune apps and shell pieces (Vulkan via asahi_icd.aarch64.json / libvulkan_asahi.so): 'gpu (GPU: Apple M1 (G13G B1))' (Honeykrisp hardware Vulkan active out of the box).
  - No Flatpak installed on this dev disk yet to sample inside a sandbox; will record a Flatpak reading on next sandbox test.
- 2026-12-23T13:33Z Verified live sandboxed Flatpak hardware GPU acceleration on bare-metal M1 (7.4.0-rouge-apple, 253cc2fe, stock fdsdk Mesa 26.2.8, volatile signed offline repo under /tmp):
  - Sandbox (/.flatpak-info=True, devices=dri; under Rouge's flatpak ceiling) exposed /dev/dri/{card0,card1,renderD128}.
  - Vulkan: vkCreateInstance rc=0 -> Apple M1 (G13G B1), deviceType=1 (integrated GPU), Vulkan API 1.4.354, vendor 0x10005 (Honeykrisp).
  - OpenGL ES: EGL 1.5 on GBM /dev/dri/renderD128 -> GL_VENDOR=Mesa, GL_RENDERER=Apple M1 (G13G B1), GL_VERSION=OpenGL ES 3.2 Mesa 26.2.8 (zero llvmpipe fallback).
  - Completes os-coordinator #3519 Step 1 (session + Flatpak GPU readings on M1); aurora-silicon/mesa packaging stays gated on an explicit owner proposal when M3-M6 hardware is a testable target.
