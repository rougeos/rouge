---
id: T605
title: Apple Neural Engine (vane / aurora-lily) and aura bootloader bring-up for M3-M6
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:24Z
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
