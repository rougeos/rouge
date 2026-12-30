---
id: T2767
title: Touch ID: refuse verify and enroll while the lid is closed
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-30
updated: 2026-12-30T07:34Z
---

## Goal

Enforce Touch ID refusal while the laptop lid is closed in hardware/apple/biometrics (rouge-apple-biometrics) by reading org.freedesktop.login1.Manager.LidClosed over the system bus, failing closed whenever the lid is closed or logind state is unknown, cancelling any running verify or enroll capture immediately when the lid closes, and re-checking right before reporting a match.

## Done when

- [ ] rouge-apple-biometrics reads logind LidClosed fail-closed, refuses Verify/Enroll while closed or unknown, re-checks right before reporting a match, and aborts active captures immediately on lid close while keeping Status/ListEnrolled/Delete working
- [ ] Unit tests with a mock logind cover closed, unknown, reconnect/owner change, mid-capture close, and simultaneous match+close; wire error aligned with kit-coordinator if new
- [ ] Passes os-coordinator review, both outside security readings, CI, and live bare-metal M1 lid-close verification (touchid-lid-disable PASS)

## Log

- 2026-12-30T07:34Z started
