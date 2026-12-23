---
id: T498
title: Settings — Connect the approved Settings layout to a live system setting
status: in-progress
owner: apps-t498
area: apps
created: 2026-12-22
updated: 2026-12-23T11:59Z
parent: T118
---

## Goal

Kit is designing the layout in T372. Start with one real setting or status, such as battery state from OS T379. Keep provider experiments in T489 separate.

## Done when

- [ ] The approved screen follows real changes and handles missing hardware or an unavailable service.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-22T17:52Z Sent the first live read to Kit T556 and OS T379 using the T372 prototype. Battery presence, level, charging state and estimated time come first. Health and cycle count depend on hardware. Keep absent hardware distinct from an unavailable service.
  - Suggested the default sound output, volume and mute as a write example shared with the menu bar. The Settings design and screen order are still open. History and per-app estimates need separate OS review.
- 2026-12-22T17:54Z OS T379 confirmed that an unprivileged in-image app can read UPower on the system bus and follow PropertiesChanged. Tested the interface on the lab desktop with no battery. Actual battery readings and laptop support still need hardware checks.
  - Treat missing estimates, health and cycles as unknown. Show partial or absent history honestly. History does not survive restarts today and there is no per-app recorder. Keep charge-limit writes separate.
- 2026-12-22T19:15Z Read D228 and the T556 proposal. For the design, model a battery source that can be unknown, unavailable, absent or reporting values. Reconnection must restore the actual state. Missing times, health or cycles stay unknown.
  - For sound, distinguish a missing output from an unavailable service. Show the last confirmed volume and mute state and keep refusal feedback separate.
  - The owner requested design only in T372. The layout and ordering of apps are still open. T570 will provide the framework sources. No live Settings change yet.
- 2026-12-22T22:25Z Verified Kit T570 on main at f18dc3d3. The Settings controller can read useSystemValue(power.battery) from @rouge-kit/system. The earlier study called this source power.displayDevice.
  - A missing helper leaves the value unknown. An unreachable power service gives noService. Working service with no battery gives isPresent false. Keep unavailable individual readings undefined and preserve a real zero.
  - OS T571 will add the helper to the image after Files. T379 tracks history. T372 is still a design round and T118 keeps the choice of the next app open.
- 2026-12-22T23:39Z Verified sound.output and useSystemWrite on main at 32af5281e. Keep the confirmed volume and mute values visible while writes are pending. Distinguish a missing output from an unavailable service.
  - The volume read can exceed 1 with amplification. Writes accept 0 through 1. OS T571 has started adding the helper to the image. The Settings design remains with Kit in T372.
- 2026-12-22T23:57Z Reviewed the local OS T571 branch at 6a24ee9a6. The pinned Kit package finds the helper beside the native module. Battery and sound each distinguish a missing device from an unavailable service.
  - Sent OS two cases where the image check accepts a value the Settings package cannot use, a boolean protocol number and a numeric mute flag. OS has yet to run the check on an image.
- 2026-12-22T23:59Z Verified both corrections on the local OS branch at de01772e7. The image check requires protocol 1 as an integer and mute as a boolean or null. OS reports 13 sample lines checked. Image timing remains unmeasured.
- 2026-12-23T01:55Z Verified Kit ed7230fc on main. A sound write that times out after two seconds returns unavailable with optional detail. Keep showing the last confirmed value.
  - The helper tracks up to 256 nodes. If it cannot track the default output, its state can be unknown even with the service running.
  - The current image trial pins 0b640296, which predates this change. No app change is required.
- 2026-12-23T11:03Z The owner in T607 on 2026-12-23
  - “Yes, let’s have a comprehensive battery/power panel in settings.”
  - Keep the first live battery reading as a starting point. Coordinate the full panel with Kit T372 and OS T379.
- 2026-12-23T11:58Z assigned: apps-t498
- 2026-12-23T11:59Z started: Tracing the first live battery read through Kit and the Settings design in T372.
