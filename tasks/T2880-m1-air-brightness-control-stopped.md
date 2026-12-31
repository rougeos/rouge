---
id: T2880
title: M1 Air: brightness control stopped working on Image 34
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-31
updated: 2026-12-31T07:23Z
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
- 2026-12-31T07:23Z Live diagnosis on M1 Air (Image 34, 1.20261231.10477, Desktop 82):
  - The backlight, the power service (com.rougeos.Power) and the brightness keys work live on the machine.
  - Confirmed fault: automatic brightness stays off after a start, since rouge-power called net.hadess.SensorProxy.ClaimLight before the session was active on seat0 and sensor.rs returned OwnerOutcome::WaitForReappear instead of retrying when SessionActive(true) arrives (leaving sensor_state='no_data').
  - A second oddity in the screen's driver is noted privately. Confirming with owner whether the Control Center slider, early-boot keys, or automatic brightness was what failed.
  - Set display scale to 1.75 via the compositor control socket as requested.
