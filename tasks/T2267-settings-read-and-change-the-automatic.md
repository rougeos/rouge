---
id: T2267
title: Settings — Read and change the automatic screen lock delay
status: queued
owner: apps-lock-setting
area: apps
created: 2026-12-28
updated: 2026-12-28T01:14Z
parent: T498
---

## Goal

T2205 delivered the automatic screen lock preference. Prepare the Settings controller independently of the design in T372. Keep it separate from sleep on battery and on mains power.

Use a disposable provider. Do not change a real lock timeout or choose the final list of durations.

## Done when

- [ ] Check the default, an explicit duration, never and restoring the default through the shared source. Include a value not in a possible menu and an unavailable provider.
- [ ] Check a refused write and a change from another reader. Leave a small private controller draft or report the concrete missing interface.
