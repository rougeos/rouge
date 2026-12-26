---
id: T749
title: Mac weekly organization review — hardware/apple and variant packaging
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T11:10Z
---

## Goal

Read every file under hardware/apple/, os/elements/variants/apple/, os/files/variants/apple/, and os/services/audio-dsp/ (separating main from active branches mac/t600-audio-dsp-v2 and mac/t477-biometrics-varlink).

Identify code in the wrong folder, duplicated helpers, stale docs or READMEs that no longer match main, overgrown modules, inconsistent naming, and missing test/doc placement rules. Rank small behavior-preserving cleanups without disturbing branches in flight.

## Done when

- [x] Inventory all Mac variant code, elements, files, tests, and docs on main vs active branches
- [x] Identify out-of-place files, stale docs, duplication, and boundary mismatches with concrete file references
- [x] Produce a ranked list of small staged follow-ups (safe around T600 and T477) and log findings on the task

## Log

- 2026-12-23T11:10Z Completed read-only inventory of Mac area code, packaging, tests, and docs (main vs active T600 and T477 branches):
  - main baseline: 92 files / 42,997 lines / 1,764 KiB across hardware/apple/ (57 files, 36,046 lines), os/elements/variants/apple/ (7 files), os/files/variants/apple/ (14 files), and os/services/audio-dsp/ (14 files).
  - In-flight branches: mac/t600-audio-dsp-v2 (+1,727 lines, removes alsa_volume_lock, splits integration_tests.rs) and mac/t477-biometrics-varlink (-7,068 lines net, deletes D-Bus/auth/daemon stack, adds Varlink protocol.rs + socket unit).
  - Merge-collision hotspots noted: os/elements/variants/apple/config.bst and os/files/variants/apple/allowed-paths are touched by both T600 and T477.
- 2026-12-23T11:10Z checked: Inventory all Mac variant code, elements, files, tests, and docs on main vs active branches
- 2026-12-23T11:10Z Identified concrete out-of-place boundaries, stale docs/probes, duplication, and overgrown files:
  - Boundary: os/elements/variants/apple/config.bst imports systemd/sysusers/udev/kargs/audio-dsp alongside dracut.conf.d/modprobe.d, forcing rouge/initramfs.bst rebuilds on every runtime unit/profile edit. hardware/apple/auto-brightness/ contains hardware-agnostic session logic that belongs in kit/os once wired (keeping only Apple profiles under variants/apple).
  - Stale probes & docs on main: rouge-hil.py _probe_speaker_dsp_tuning globs *.toml instead of *.json and falsely matches stock PipeWire demonic.conf; _probe_auto_brightness checks a non-existent system unit; kernel-audit/7.4.0-aurora-beta.md still labels pushed rev2 T470/T595 commits as local unpushed and ANE Kconfig without proposed label.
  - In-branch pre-merge catches (to fix on T600 rebase after G2 and before T477 merge): T600 audio-dsp README.md still says 512-frame/10.67ms and unit comment says Stage C1a; T600 rebase must keep main's CONFIG_SND_SOC_APPLE_MACAUDIO=m + 6 audit disables; T477 biometrics.bst needs tracked refs.
  - Hygiene & monoliths: hardware/apple/ lacks a top-level README.md; hardware/apple/sep/ lacks LICENSE and .gitignore; rouge-hil.py (3,158 lines) and test_fwextract.py (3,891 lines) are ready for clean modular splits. Profile-loader duplication (~175 lines between auto-brightness and audio-dsp) and 40-line uapi helpers (sep vs biometrics) are intentionally left unshared for now.
- 2026-12-23T11:10Z checked: Identify out-of-place files, stale docs, duplication, and boundary mismatches with concrete file references
- 2026-12-23T11:10Z Ranked 7 behavior-preserving follow-ups safely ordered around T600 and T477:
  - 1. Fix in-branch T600 (README/unit comments + defconfig-fragment rebase) and T477 (biometrics.bst pin) before merge.
  - 2. Safe now: fix rouge-hil.py demonic.conf/.json and auto-brightness probes, plus update kernel-audit/7.4.0-aurora-beta.md (update touchid_internal probe right after T477 lands).
  - 3. Safe now: add hardware/apple/README.md + sep/LICENSE + sep/.gitignore + Cargo.toml publish=false hygiene.
  - 4. After T600 + T477 land: split variants/apple/config.bst into initramfs-only vs runtime config so initramfs stops rebuilding on unit/profile edits.
  - 5. Safe now: split rouge-hil.py into serial vs matrix modules and split test_fwextract.py by subsystem.
  - 6. After T477 lands: extract biometrics/src/backend.rs mock module (601 lines) and move sep inline tests into tests/.
  - 7. During T601 wiring with kit-coordinator: relocate hardware-agnostic auto-brightness crate out of hardware/apple/.
- 2026-12-23T11:10Z checked: Produce a ranked list of small staged follow-ups (safe around T600 and T477) and log findings on the task
- 2026-12-23T11:10Z done

## Result

Completed weekly Mac area organization audit across hardware/apple/, variants/apple/, and os/services/audio-dsp/ (main vs T600/T477). Produced a 7-stage ranked cleanup plan catching initramfs cache invalidation in config.bst, stale rouge-hil.py probes (demonic.conf false positive), stale kernel-audit/T600 README lines, and safe post-T600/T477 splits.
