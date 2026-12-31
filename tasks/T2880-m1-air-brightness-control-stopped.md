---
id: T2880
title: M1 Air: brightness control stopped working on Image 34
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-31
updated: 2026-12-31T07:16Z
---

## Goal

Brightness control stopped working on M1 Air after updating to Image 34 (Desktop 82).

Owner, 2026-12-30 (M1 Air on Image 34):

Brightness control stopped working.

Measure on M1 Air whether the regression is in the Apple Silicon backlight device/permissions/kernel, the OS backlight/D-Bus service, or Desktop 82 brightness key handling / OSD, and coordinate the fix with kit-coordinator or os-coordinator if it lives outside hardware/apple.

## Done when

- [ ] Identify the exact cause of broken brightness control on M1 Air Image 34 (hardware/kernel vs OS service vs Desktop 82 key/OSD path).
- [ ] Fix brightness control and verify hardware brightness keys and slider both change screen brightness cleanly on M1 Air.

## Log

- 2026-12-31T07:16Z started
