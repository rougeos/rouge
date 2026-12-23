---
id: T601
title: Rouge-native keyboard backlight and ambient-light auto-brightness service (inspired by kbd-light)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:21Z
---

## Goal

Build Rouge's own hardware-agnostic keyboard backlight and ambient-light auto-brightness service (taking design inspiration from aurora-silicon/kbd-light rather than shipping it verbatim), with declarative Apple Silicon hardware profiles.

Drives keyboard backlight and optional display auto-brightness from the ambient light sensor (ALS), wakes the keyboard backlight on trackpad/keyboard/mouse activity, exposes clean Settings ownership, and meets Rouge's strict service hardening rules (dedicated UID, zero capabilities, systemd-analyze security <= 1.0).

## Done when

- [ ] Service design, Settings/D-Bus ownership, and security threat list aligned with os-coordinator and apps-coordinator
- [ ] Hardware-agnostic service + Apple Silicon profile pass unit tests, outside security reading, and CI
- [ ] Bare-metal M1 verifies smooth ALS-driven keyboard backlight and activity wake/idle dimming
