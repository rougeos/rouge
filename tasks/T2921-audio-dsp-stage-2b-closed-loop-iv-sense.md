---
id: T2921
title: Audio DSP Stage 2b: closed-loop IV-sense thermal protection and upstream per-model speaker profiles
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-31
updated: 2026-12-31T10:01Z
parent: T600
---

## Goal

Implement full closed-loop IV-sense thermal speaker protection in rouge-audio-dsp (Stage 2b) and support reusing MIT-licensed upstream per-model thermal/DSP speaker configs so Rouge achieves full, safe macOS-like loudness across Apple Silicon Macs — including models not physically on hand for manual calibration.

Owner, 2026-12-31:

Aren't there already calibration values out there for macbook air m1 speakers as part of asahi that we can reuse? We won't always have all hardware on hand to calibrate.
Let's actually implement the whole thing in our system then. Let's do the closed loop part.

Scope:
- Keep Stage 2a (mac/t600-stage2a-thermal-limiter: lookahead peak limiter, excursion HP, persistent open-loop RMS governor, fail-closed verifier) moving as the fast foundation so the M1 Air gets an immediate safe loudness bump first (Bricks First).
- Build Stage 2b on top of Stage 2a: real-time closed-loop IV-sense capture (e.g. pcmC1D2c) tracking live per-channel voice-coil resistance/temperature and throttling dynamically, failing closed (immediate revoke + drop) on sense stall, sample desync, invalid impedance, or thermal ceiling breach.
- Support loading MIT-licensed upstream per-model thermal and acoustic DSP profiles (with proper MIT NOTICE per D477) so every supported Apple Silicon chassis gets calibrated full-range protection without manual per-model lab calibration. Keep any private hardware observations/measurements strictly in wire-specs (D193).
- Require full G1 synthetic-IV-sense VM harness tests, dual outside security reviews (Codex + AGY), os-coordinator review, and explicit owner sign-off before enabling full-headroom ceilings on bare metal.

## Done when

- [ ] Design closed-loop IV-sense thermal model, fail-closed sense-fault invariants, and MIT-licensed upstream per-model profile ingestion (with NOTICE) and get os-coordinator review.
- [ ] Implement Stage 2b closed-loop IV-sense protection in os/services/audio-dsp with synthetic IV-sense G1 soak & fault-injection tests (sense stall, bad impedance, thermal runaway, sudden loud bursts, restarts).
- [ ] Pass dual outside security reviews (Codex + AGY) and os-coordinator final review, then verify stepped bare-metal loudness on M1 Air with owner approval and land on main.

## Log

- 2026-12-31T10:01Z Owner confirmed (2026-12-31): plan to both reuse MIT-licensed upstream per-model speaker profiles (with NOTICE per D477) AND build/tune our own profiles where needed (e.g., for models we have on hand or want custom tuning on).
- 2026-12-31T10:01Z Owner confirmation relayed by lead-coordinator (#20831): design rouge-audio-dsp Stage 2b to support both reusing MIT-licensed upstream per-model thermal/DSP speaker profiles (with proper MIT NOTICE per D477) and shipping/tuning Rouge-native profiles where custom tuning or physical hardware is available.
