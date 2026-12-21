---
id: T316
title: Hardware-agnostic speaker DSP and IV-sense protection service (os/services/audio-dsp)
status: in-progress
owner: mac-coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T09:37Z
---

## Goal

Owner: mac-coordinator.

Candidate implementation for D192 and T300 (Q178) on branch `base/audio-dsp` in worktree `build/worktrees/sound-dsp`.

Moves the zero-dependency single-process Rust speaker DSP and IV-sense thermal/excursion protection engine into `os/services/audio-dsp/`, following `os/docs/service.md` and `os/services/example/`.

Runs as dedicated system user `rouge-audio-dsp` (proposed fixed UID 851 in `os/files/services/users`, kept local to the branch until merge), group `audio`, zero capabilities by default, `ProtectSystem=strict`, `PrivateNetwork=yes`, `DevicePolicy=closed` allowing only `char-alsa rw` and `char-hidraw r`.

Opens only the matched internal speaker PCM/mixer devices, read-only `/usr/share/rouge-audio-dsp/profiles/*.json`, read-only DT/DMI model IDs, and read-only IIO/hidraw lid-angle + hwmon sensors; headphones and external outputs are left untouched.

Fail-safe on crash/exit (`panic = "abort"`): on Apple Silicon `snd-soc-macaudio`, the kernel 250 ms speaker-protection lease expires and clamps hardware speaker gain back to its safe low-power ceiling automatically; on non-Apple platforms without a kernel lease, playback falls back to unboosted plain output at safe gain.

## Done when

- [x] os/services/audio-dsp/ crate, hardened unit, sysusers.conf (proposed UID 851), BuildStream element, and allowed-paths committed on branch base/audio-dsp
- [x] 11/11 unit/integration tests, --selftest, and --benchmark (<1% CPU at 48 kHz) pass with zero warnings
- [ ] Both outside reviews (correctness + security) pass and Q178 / T302 open points are settled before landing into os/files/services/users and image stacks

## Log

- 2026-12-21T09:37Z checked: os/services/audio-dsp/ crate, hardened unit, sysusers.conf (proposed UID 851), BuildStream element, and allowed-paths committed on branch base/audio-dsp
- 2026-12-21T09:37Z checked: 11/11 unit/integration tests, --selftest, and --benchmark (<1% CPU at 48 kHz) pass with zero warnings
- 2026-12-21T09:37Z Committed os/services/audio-dsp/ (zero-dep MIT Rust crate, hardened unit, sysusers.conf with proposed UID 851, README with Threat List and fail-safe analysis), os/elements/services/audio-dsp/audio-dsp.bst, and os/files/services/audio-dsp/allowed-paths on branch base/audio-dsp.
  - Verified: RUSTFLAGS=-D warnings cargo check --all-targets --offline PASS, 11/11 release tests PASS, --selftest PASS, --benchmark 0.198%/0.243%/0.257% CPU (506x/411x/389x realtime) at 48 kHz.
