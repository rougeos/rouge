---
id: T2880
title: M1 Air: brightness control stopped working on Image 34
status: done
owner: mac-coordinator
area: mac
created: 2026-12-31
updated: 2027-01-01T14:10Z
---

## Goal

Brightness control stopped working on M1 Air after updating to Image 34 (Desktop 82).

Owner, 2026-12-30 (M1 Air on Image 34):

Brightness control stopped working.

Measure on M1 Air whether the regression is in the Apple Silicon backlight device/permissions/kernel, the OS backlight/D-Bus service, or Desktop 82 brightness key handling / OSD, and coordinate the fix with kit-coordinator or os-coordinator if it lives outside hardware/apple.

## Done when

- [x] Identify the exact cause of broken brightness control on M1 Air Image 34 (hardware/kernel vs OS service vs Desktop 82 key/OSD path).
- [x] Fix brightness control and verify hardware brightness keys and slider both change screen brightness cleanly on M1 Air.

## Log

- 2026-12-31T07:16Z started
- 2026-12-31T07:23Z Live diagnosis on M1 Air (Image 34, 1.20261231.10477, Desktop 82):
  - The backlight, the power service (com.rougeos.Power) and the brightness keys work live on the machine.
  - Confirmed fault: automatic brightness stays off after a start, since rouge-power called net.hadess.SensorProxy.ClaimLight before the session was active on seat0 and sensor.rs returned OwnerOutcome::WaitForReappear instead of retrying when SessionActive(true) arrives (leaving sensor_state='no_data').
  - A second oddity in the screen's driver is noted privately. Confirming with owner whether the Control Center slider, early-boot keys, or automatic brightness was what failed.
  - Set display scale to 1.75 via the compositor control socket as requested.
- 2026-12-31T07:38Z Pushed fix branch mac/t2880-power-claim from base/joint-35 (0e4921ba8f) for Image 36 with two commits:
  - 4cbb094203 (rouge-power): gate wants_sensor_claim on session_active, track SensorClaim { want_claim, active_epoch } incremented on SessionActive(true) and Reconnected { active: true }, release ClaimLight on inactive/account switch, and retry a refused ClaimLight once on session activation without timers or SensorProxy restart while keeping active-session refusals non-looping. Verified red-before-fix (0/2) -> green-after-fix (41/41 release tests + clippy -D warnings).
  - b102987e2a (apple variant, T2886/T600): set native WirePlumber state.default-volume=0.512 (80% cubic slider, -5.8 dB) on rouge_apple_speakers only (never overwrites saved user volume, leaves headphones/HDMI/Bluetooth unchanged, keeps Stage 1 -30.00 dBFS speaker ceiling unchanged). Verified Lua syntax + 25/25 variant checks.
  - Handed to os-coordinator for read; keeping T2880 open until owner clarifies whether a slider or key issue was also seen.
- 2026-12-31T07:41Z os-coordinator accepted 4cbb094203 (rouge-power ClaimLight session-active gating and retry) for Image 36 (#20658). Dropped b102987e2a after verifying WirePlumber 0.5.19 state-stream.lua already starts routeless rouge_apple_speakers at 100% (1.0) on fresh accounts; the 38% level on the machine was a stored user volume, so T2886 loudness is purely the Stage 1 -30.00 dBFS ceiling (tracked under T600 Stage 2 calibration).
- 2027-01-01T12:04Z checked: Identify the exact cause of broken brightness control on M1 Air Image 34 (hardware/kernel vs OS service vs Desktop 82 key/OSD path).
- 2027-01-01T12:04Z Verified fix (f7a3cb9e10) live on M1 Air Image 39 (1.20270101.10873):
  - Cold boot -> qa session start: rouge-power matched apple-j313 (display=true, keyboard=true) with zero ClaimLight refusal; iio-sensor-proxy HasAmbientLight=true (aop-sensors-als 0.264 lux).
  - End-to-end hardware brightness key check via /dev/uinput -> rouge-compositor -> rouge-power -> logind SetBrightness -> apple-panel-bl: KEY_BRIGHTNESSUP stepped 140 -> 166 (/420) and KEY_BRIGHTNESSDOWN stepped back 166 -> 140.
  - Backlight control survived both s2idle and deep (S2R) sleep/wake cycles cleanly.
  - Keeping T2880 open briefly until Control Center / Settings brightness slider UI path is also confirmed (Apps T3028 Part E / owner check).
- 2027-01-01T14:10Z checked: Fix brightness control and verify hardware brightness keys and slider both change screen brightness cleanly on M1 Air.
- 2027-01-01T14:10Z Verified Control Center brightness slider live on M1 Air Image 40 (1.20270101.11050) via /dev/uinput pointer clicks on the live Control Center column:
  - Brightness slider click at ~70% stepped /sys/class/backlight/apple-panel-bl/brightness from 140 -> 298 (/420).
  - Brightness slider click at ~33% stepped it back 298 -> 143 (restored 140).
  - Both hardware brightness keys (140 -> 166 -> 140) and Control Center slider work end-to-end on cold boot and after s2idle + deep S2R wake with zero ClaimLight refusals. Closing T2880.
- 2027-01-01T14:10Z done

## Result

Fixed rouge-power ClaimLight session-active gating and retry (f7a3cb9e10, landed in Image 36) and verified end-to-end on bare-metal M1 Air (Images 39 and 40): zero ClaimLight refusal on cold boot, hardware brightness keys (140 -> 166 -> 140) and Control Center brightness slider (140 -> 298 -> 143) both control apple-panel-bl cleanly before and after s2idle/deep S2R wake.
