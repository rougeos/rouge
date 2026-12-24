---
id: T598
title: Apple Silicon display shape (notch, rounded corners), camera indicator, and built-in Display P3
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-24T08:43Z
---

## Goal

Wire the Linux DRM/sysfs interfaces our Apple Silicon kernel exposes into Rouge's own compositor and desktop stack (no third-party daemon).

Covers screen cutout and hardware corner radii (dcp-notch.h, already in our 7.4 kernel), the hardware camera privacy indicator (dcp-indicator), and opt-in built-in Display P3 (#7611 after the Aurora Beta kernel rebase).

Coordinate with kit-coordinator so desktop/compositor consumes these Linux interfaces natively for notch-aware menu bar layout (T430), hardware corner radii (T554), wide-gamut P3 (T529/T531), and camera privacy status.

## Done when

- [x] Public Linux DRM/sysfs UAPI for screen shape, camera privacy indicator, and built-in Display P3 verified on our kernel and handed to kit-coordinator
- [ ] Compositor and menu bar consume screen shape and corner geometry cleanly on bare-metal M1 (and notch-equipped Apple Silicon laptops when tested)
- [ ] Built-in Display P3 and camera privacy indicator verified end to end on bare-metal M1

## Log

- 2026-12-23T03:23Z Handed public Linux DRM/sysfs ABI (notch connector property, capture_privacy_indicator + capture_active POLLPRI, plus upcoming #7561 scaled cursor and #7611 Display P3) to kit-coordinator (#3499).
  - kit-coordinator opened T606 in area kit (#3502) for the desktop side (compositor reading panel cutout for bar/rounded desktop layout and omitting duplicate capture indicators where the kernel draws one); Display P3 aligns with T529/T531.
- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T07:24Z Verified live card1-eDP-1 properties on bare-metal M1 (7.4.0-rouge-apple) and handed exact values to kit-coordinator (#4132) for T606 and T529/T531:
  - panel_geometry exposes 2560x1600, 286x179 mm, 227 ppi, safe_area, cutout, corner_radius, and camera_above_active_area=1.
  - EDID synthesized by apple-drm (dcp-display-metadata.c) already reports calibrated Display P3 primaries (R 0.6797/0.3203, G 0.2646/0.6904, B 0.1504/0.0596, W 0.3125/0.3291, gamma 2.2) alongside DRM Colorspace property.
- 2026-12-23T23:06Z Documented the public Linux DRM/sysfs ABI links for T606 (panel cutout/notch geometry and kernel capture privacy indicator) in our public kernel fork (rougeos/linux-apple, tag rouge-apple-7.4.0-rev3):
  - Documentation/gpu/apple-dcp-notch.rst
  - Documentation/ABI/testing/sysfs-class-drm-apple-notch
  - Documentation/ABI/testing/sysfs-class-drm-apple-cutout
  - Documentation/ABI/testing/sysfs-capture-privacy-indicator
  - Documentation/ABI/testing/sysfs-module-capture-privacy
  - Documentation/ABI/testing/sysfs-platform-apple-isp
  - Verified live on M1 (card1-eDP-1): panel_geometry, camera_above_active_area, corner_radius, capture_indicator, and capture_privacy_indicator are all 0444 (readable by ordinary session users); Rouge currently boots with capture_privacy.mode=0 (off).
- 2026-12-24T08:43Z Verified live apple-drm public DRM UAPI on bare-metal M1 (main 1291708fd, 7.4.0-rouge-apple) using compositor control socket {"cmd":"display_properties"} (T537) and libdrm plane formats, and sent the Apple Silicon column to os-coordinator (T529) and kit-coordinator (T531/T606):
  - The built-in screen's own color readings are in the private notes; the desktop has them.
  - CRTC: ACTIVE, CTM (mutable 3x3 matrix blob), MODE_ID, OUT_FENCE_PTR, VRR_ENABLED — no DEGAMMA_LUT or GAMMA_LUT (so ICC/tone-curve color management belongs in compositor shaders, matching T529/T531).
  - Primary plane: supports 10-bit and half-float scanout (AB4H/ABGR16161616F, XR30/XRGB2101010, AR30/ARGB2101010) plus XR24/AR24/XB24/AB24 and NV12/16/24/P010/P210/P030/P230; COLOR_ENCODING (BT.601/709/2020), COLOR_RANGE, pixel blend mode; no per-plane COLOR_PIPELINE.
  - External DP-1/DP-2: expose Colorspace (including DCI-P3_RGB_D65, BT2020_RGB, RGB_WIDE_FIXED, RGB_WIDE_FLOAT), max bpc (8..12, default 12), Broadcast RGB, color format (AUTO/RGB/YUV 4:4:4/4:2:2/4:2:0), and HDR_OUTPUT_METADATA.
- 2026-12-24T08:43Z checked: Public Linux DRM/sysfs UAPI for screen shape, camera privacy indicator, and built-in Display P3 verified on our kernel and handed to kit-coordinator
