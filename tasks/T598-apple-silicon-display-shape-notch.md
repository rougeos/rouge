---
id: T598
title: Apple Silicon display shape (notch, rounded corners), camera indicator, and built-in Display P3
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:21Z
---

## Goal

Wire the Linux DRM/sysfs interfaces our Apple Silicon kernel exposes into Rouge's own compositor and desktop stack (no third-party daemon).

Covers screen cutout and hardware corner radii (dcp-notch.h, already in our 7.4 kernel), the hardware camera privacy indicator (dcp-indicator), and opt-in built-in Display P3 (#7611 after the Aurora Beta kernel rebase).

Coordinate with kit-coordinator so desktop/compositor consumes these Linux interfaces natively for notch-aware menu bar layout (T430), hardware corner radii (T554), wide-gamut P3 (T529/T531), and camera privacy status.

## Done when

- [ ] Public Linux DRM/sysfs UAPI for screen shape, camera privacy indicator, and built-in Display P3 verified on our kernel and handed to kit-coordinator
- [ ] Compositor and menu bar consume screen shape and corner geometry cleanly on bare-metal M1 (and notch-equipped Apple Silicon laptops when tested)
- [ ] Built-in Display P3 and camera privacy indicator verified end to end on bare-metal M1
