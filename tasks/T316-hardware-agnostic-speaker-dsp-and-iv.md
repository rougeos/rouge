---
id: T316
title: Hardware-agnostic speaker DSP and IV-sense protection service (os/services/audio-dsp)
status: in-progress
owner: mac-coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T02:16Z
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
- 2026-12-21T10:19Z Coordinator: the Mac work's first landing is planned in three stages on its task T324 (area mac): the kernel patches, the keeper of the machine's secret, then the rest, with Apple's sound profiles moved out of this service into hardware/apple/. Conditions given: each stage read for the rule on private notes before its first push (a pushed branch is public), the outside readings run by me at the merge, the kernel's base named and pinned
- 2026-12-22T02:16Z Stage C1a started on base/audio-dsp (rebased onto main e50f2fc4) following the OS coordinator's 7 Stage C conditions (#1222).
  - Decoupling all maker profiles out of os/services/audio-dsp/, dropping lid-angle/hidraw and future acoustic tuning (D192/Q178) so scope is strictly safe speaker protection, replacing amixer subprocesses with direct Linux ALSA ioctls, enforcing the no-kernel-guard digital-only invariant, and adding the generic VM no-profile test (part AD in accounts.py).
