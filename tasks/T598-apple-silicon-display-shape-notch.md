---
id: T598
title: Apple Silicon display shape (notch, rounded corners), camera indicator, and built-in Display P3
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:24Z
---

## Goal

Wire the Linux DRM/sysfs interfaces our Apple Silicon kernel exposes into Rouge's own compositor and desktop stack (no third-party daemon).

Covers screen cutout and hardware corner radii (dcp-notch.h, already in our 7.4 kernel), the hardware camera privacy indicator (dcp-indicator), and opt-in built-in Display P3 (#7611 after the Aurora Beta kernel rebase).

Coordinate with kit-coordinator so desktop/compositor consumes these Linux interfaces natively for notch-aware menu bar layout (T430), hardware corner radii (T554), wide-gamut P3 (T529/T531), and camera privacy status.

## Done when

- [ ] Public Linux DRM/sysfs UAPI for screen shape, camera privacy indicator, and built-in Display P3 verified on our kernel and handed to kit-coordinator
- [ ] Compositor and menu bar consume screen shape and corner geometry cleanly on bare-metal M1 (and notch-equipped Apple Silicon laptops when tested)
- [ ] Built-in Display P3 and camera privacy indicator verified end to end on bare-metal M1

## Log

- 2026-12-23T03:23Z Handed public Linux DRM/sysfs ABI (notch connector property, capture_privacy_indicator + capture_active POLLPRI, plus upcoming #7561 scaled cursor and #7611 Display P3) to kit-coordinator (#3499).
  - kit-coordinator opened T606 in area kit (#3502) for the desktop side (compositor reading panel cutout for bar/rounded desktop layout and omitting duplicate capture indicators where the kernel draws one); Display P3 aligns with T529/T531.
- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
