---
id: T324
title: First landing proposal: migrate Apple Silicon work into hardware/apple/ (D193)
status: in-progress
owner: coordinator
area: mac
created: 2026-12-21
updated: 2026-12-21T12:26Z
---

## Goal

Prepare the staged migration proposal required by D193 and os-coordinator before landing `hardware/apple/` onto `main`.

Covers three ordered stages:
- Stage A (`base/variant-apple`): `hardware/apple/kernel/` (GPL-2.0, LICENSE + SPDX headers on every file, curated Rev 6g patch stack) wired into `os/elements/variants/apple/kernel.bst` and passing the CI `variant apple (aarch64)` job.
- Stage B (`base/apple-machine-secret`): `hardware/apple/sep/` (`rouge-sep` / `/usr/libexec/rouge/variants/apple/machine-secret`), passing variant-check, MS2 seam test, and both outside reviews (correctness + security).
- Stage C (`base/apple-hardware`): `hardware/apple/audio/profiles/` (Apple chassis profiles decoupled from generic `os/services/audio-dsp/`), `hardware/apple/fprintd/`, and `hardware/apple/hil/` (`rouge-hil` bare-metal regression suite).

Strict D193 boundary: all Apple interface wire specs and clean-room observations stay strictly out of this public repository (destined only for a verified-private `rougeos/wire-specs` repo).

## Done when

- [x] Complete inventory (folders, file counts, sizes) of what moves into hardware/apple/ and what stays out (wire specs to private rougeos/wire-specs, .work, raw observations)
- [x] Every candidate file audited line-by-line confirming zero Apple interface notes, raw observations, secrets, personal details, hostnames, or Apple firmware
- [ ] Staged landing plan with branches, CI job/minute/cache impact, and outside review checkpoints accepted by os-coordinator before any big push

## Log

- 2026-12-21T10:18Z Completed read-only D193 first-landing migration audit and inventory across the Mac repository (HEAD 412eb72).
  - Total moving into hardware/apple/: 91 files (1.55 MiB) across 3 stages, plus hardware/apple/kernel/LICENSE (GPL-2.0-only).
  - Stage A (branch base/variant-apple -> hardware/apple/kernel/, GPL-2.0-only): 33 active Rev 6g Linux patches (893.5 KiB) plus pre-unified base patches/drivers if needed against the pinned upstream aurora-silicon/linux ref; aura bootloader patch stays out for the future boot-pieces seam.
  - Stage B (branch base/apple-machine-secret -> hardware/apple/sep/, MIT): 24-29 files (408.0 KiB, excluding prebuilt musl binary, target/, Arch mkinitcpio, and PAM files); installs only /usr/libexec/rouge/variants/apple/machine-secret and machine-secret.conf.
  - Stage C (branch base/apple-hardware -> hardware/apple/{audio,fprintd,hil}/, MIT): 29 files (280.8 KiB: 11 audio profiles/phase1 configs, 13 fprintd sources/dbus/unit, 5 hil scripts/baselines); Apple audio profiles decouple cleanly from generic os/services/audio-dsp/.
  - Strictly staying OUT (114,033 files, 16.49 GiB): 6 wire-spec docs and 3 observation files (167.3 KiB) -> private rougeos/wire-specs repo only; 5 cleanroom-observer working dirs (562.4 MiB), .work/ builds (14.4 GiB), target/ dirs (419.9 MiB), prebuilt binaries (1.79 MiB), and historical bring-up specs/crates stay out forever.
  - Pre-push cleanups caught by line-by-line audit (zero secrets, serials, hostnames, or Apple firmware found): remove one personal username in a passkey unit test, remove one local home path in rouge-hil.py, strip wire-spec/observation comments in 6 kernel patches (including removing unused MTP_CLK_SLOWDOWN comment block), switch all MIT OR GPL-2.0-only headers outside hardware/apple/kernel/ to strict MIT, prepend GPL-2.0-only SPDX headers to all Stage A patches, align state_dir from keeper/sep to keeper/apple per hardware-variant.md, and update os/tools/ci-keys VARIANT_KERNEL_KEY to hash hardware/apple/kernel/ plus add apple to base.yml variant options.
  - CI impact (manual workflow_dispatch only, 0 extra jobs/cache drift on generic pushes): Stage A +1 ubuntu-24.04-arm job (~60-85 min cold kernel, ~10-15 min warm, +100-150 MB cache own-aarch64-vkernel-apple-*); Stage B +1 warm job (~12-18 min, 0 MB new cache, plus MS2 + both outside reviews); Stage C +1 warm job (~12-18 min, 0 MB new cache, plus both outside reviews for fprintd).
- 2026-12-21T10:18Z checked: Complete inventory (folders, file counts, sizes) of what moves into hardware/apple/ and what stays out (wire specs to private rougeos/wire-specs, .work, raw observations)
- 2026-12-21T10:18Z checked: Every candidate file audited line-by-line confirming zero Apple interface notes, raw observations, secrets, personal details, hostnames, or Apple firmware
- 2026-12-21T10:27Z Measured kernel.org upstream delta for Stage A (per os-coordinator #511) and verified Stage B/C original-work MIT provenance:
  - Upstream public third-party Apple Silicon kernel repo: https://github.com/aurora-silicon/linux (public, not ours; active M1-M5 successor/extension of AsahiLinux/linux), pinned base commit 647e0475e2eb3288e1f893e98978c0a599e8cb07 (based on Linux v7.3.0).
  - Measured delta kernel.org v7.3 -> aurora-silicon/linux 647e0475e2eb: 4,843 files changed, +1,866,434 / -13,487 lines, 74.17 MB uncompressed diff (1,962,984 diff lines; 11.85 MB xz), >12,423 commits.
  - Even slimmed to kernel + DTS only (excluding tools/asahi, tools/aurora-*, tools/testing, Documentation): 3,343 files changed, +1,442,059 / -13,275 lines, 55.32 MB uncompressed diff (8.56 MB xz).
  - Measured delta kernel.org v7.3.8 -> aurora-silicon/linux 647e0475e2eb (without pre-merging v7.3.0..v7.3.8): 9,476 files changed, +1,906,034 / -107,987 lines.
  - Contrast with our own Rouge patches atop aurora-silicon/linux 647e0475e2eb: 45-59 files, 0.97-0.99 MiB total uncompressed (966.7 KiB active Rev 6g stack; 1,011.9 KiB including 14 pre-unified files).
  - Stopping before writing kernel.bst and sending these exact numbers to os-coordinator so they can put the aurora-silicon/linux upstream input vs 55-74 MB vendored-diff question to the owner.
  - License provenance (condition 4): audited every candidate file outside hardware/apple/kernel/ (rouge-sep, rouge-fprintd, rouge-audio/phase1, rouge-audio-dsp, rouge-hil). 100% of files being relicensed from MIT OR GPL-2.0-only to strict MIT are our project's own original work from scratch (zero third-party copyright notices, zero files taken from GPL or third-party sources).
- 2026-12-21T10:31Z Owner approved dedicated rougeos/linux-apple fork of aurora-silicon/linux (rebased periodically as a tracked mac board task):
  - Kernel lives in public GPL-2.0 fork rougeos/linux-apple with our ~1 MiB of Rouge patches as clean commits on top of aurora-silicon/linux.
  - rougeos/rouge stays 100% pure MIT (no hardware/apple/kernel/ GPL folder needed).
  - os/elements/variants/apple/kernel.bst pins github:rougeos/linux-apple.git by immutable commit ref.
  - Preparing local rougeos/linux-apple commits first for os-coordinator pre-push reading before creating/pushing the GitHub fork.
- 2026-12-21T10:55Z OS coordinator: reading 1 of the kernel commits before their first push (39 commits, by a reader that did not write them, every commit's message and diff): not ready. 12 things to fix before any push, held in a local untracked file: comments and test labels that carry notes in six commits, an internal decision number, a stage name, a debug print, a title that does not match its diff, hardware identifiers readable by every program in sysfs, and a base commit that squashes the stable tree's work under one author. No binary file, no Apple copyright notice, no personal detail, no agent attribution; all added files carry a licence line. Nothing is created or pushed; the fixed range comes back for a second reading
- 2026-12-21T10:55Z reading 1: 12 must-fix, list held locally
- 2026-12-21T12:18Z reading 2 requested after fixing all 12 reading-1 items, converting v7.3.9 to a real 2-parent git merge, compile-checking all touched drivers/KUnit targets, and adding the 1-line asahi DRM driver name commit for stock Mesa compatibility
- 2026-12-21T12:24Z reading 2: 2 minor fixes (R1, R3), list held locally
- 2026-12-21T12:26Z OS coordinator: the kernel range is cleared for its first push at f1f019ce (41 commits on the merge of v7.3.9, all signed). Two readings by a reader that wrote none of it, then my own read of the last two changed commits; the findings stay in a local untracked file. The fork is created by the Mac coordinator under the owner's answer on T326 (D195), two refs pushed by name
