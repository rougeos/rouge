---
id: T605
title: Apple Neural Engine (vane / aurora-lily) and aura bootloader bring-up for M3-M6
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2027-01-01T21:46Z
---

## Goal

Track upstream Apple Neural Engine support (vane / aurora-lily) and aura bootloader updates needed for M3 through M6 hardware bring-up (including M5 MacBook Air) once the core M1-M2 bricks, Aurora Beta kernel, and Mesa are in place.

## Done when

- [ ] aura boot handoff verified for M3-M6 targets (starting with M5 MacBook Air when hardware is tested)
- [ ] Apple Neural Engine kernel driver and userspace inference runtime packaged as pinned variant elements and verified on hardware

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T07:01Z Logged os-coordinator #3979 ruling on Apple Neural Engine (CONFIG_DRM_ACCEL / CONFIG_DRM_ACCEL_ANE):
  - Held out of the rouge-apple-7.4.0-rev2 batch because /dev/accel/accel* adds a session-accessible device surface requiring both outside security readings, an explicit access-control rule on who may open the device, and a named Rouge consumer (vane / aurora-lily / local inference).
  - Keeping our focused ANE security audit (e4df85cbf) on main and will bring ANE as its own gated task once we name the consumer and device access policy.
- 2026-12-26T15:57Z Checked at idle: leaving the neural engine driver off carries no idle power cost, so it waits for a concrete consumer.
- 2027-01-01T21:08Z plain hibernation is refused by the M1's kernel today; a trial without the security chip comes next
- 2027-01-01T21:46Z In a trial the M1 Air was hibernated and came back three times out of three, with its screen, keyboard, network, sound, camera and graphics. Not in any image; how the saved memory is protected there is open.
