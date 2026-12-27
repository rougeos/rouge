---
id: T1874
title: Apple Silicon on-disk NVMe dual-boot install and T261 ESP boot bundle (M1 laptop)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-27
updated: 2026-12-27T00:49Z
---

## Goal

Owner direction (2026-12-26): start the plan to move the M1 laptop (M1 MacBook Air, j313) onto an on-disk NVMe install (dual-boot alongside macOS first, keeping macOS intact; standalone Rouge-only T474 follows after).

Build and verify the Apple Silicon on-disk UEFI boot chain and dual-boot NVMe install path:

- Stage-1 selector implementing the T261 contract (versioned boot-<seq>-<sha256_16>.bin bundles, pending-<seq> trial marker, PMU boot-error-count fallback, and /chosen/rouge,stage2-seq + rouge,stage2-skipped DT handoff, with safe proxy fallback).
- Reproducible BuildStream packaging of the Apple stage-2 ESP bundle (stage-2 loader + kernel DTBs + U-Boot) and /usr/lib/rouge/variants/apple/esp/manifest.toml wired to rouge/esp-pieces.bst.
- Dual-boot NVMe partition layout and install flow on 4096-byte logical-sector Apple NVMe (keeping macOS, iBootSystemContainer, and RecoveryOSContainer intact; adding 1 GiB FAT32 ESP, 4 KiB-sector btrfs root, and D426 swap placeholder) plus one-time macOS capture of factory ALS calibration into the SEP-backed machine area (T601).
- Bare-metal M1 laptop verification: self-booting UEFI chain (m1n1/aura -> U-Boot -> systemd-boot -> signed UKI), live rouge-update + rollback with esp-pieces, deep-sleep (s2idle), auto-brightness (T601), boot-kbd-internal, and stub-272.

## Done when

- [ ] Package reproducible Apple stage-2 ESP bundle + manifest.toml + rouge/esp-pieces.bst in os/elements/variants/apple/ and pass CI variant-check + seal-image
- [ ] Implement and unit-test T261 stage-1 selector (versioned bundle selection, SHA-256 verification, PMU error-count skip, /chosen/rouge,stage2-seq & rouge,stage2-skipped DT handoff) and verify both bundle/kernel crossings on real hardware
- [ ] Agree 4096-byte-sector + given-partition dual-boot install path with os-coordinator and document the M1 laptop dual-boot install + one-time macOS ALS calibration capture steps
- [ ] Install and boot Rouge from the M1 laptop internal NVMe alongside macOS, verifying UEFI boot, rouge-update + rollback, deep-sleep, T601 auto-brightness, boot-kbd-internal, and stub-272

## Log

- 2026-12-27T00:45Z Owner approved a public rougeos/aura fork (2026-12-26) for carrying our T261 stage-1 selector commits cleanly under GPLv2+MIT without putting GPL patches in rougeos/rouge (D122/D195). Created fork rougeos/aura.
- 2026-12-27T00:49Z Aligned with os-coordinator (#12328): OS opened T1876 (4096-byte logical sectors + given-partition install by PARTUUID, keeping existing ESP boot files and D426 swap placeholder, no partition-table write) and T1877 (signed Apple dev image publishing under rouge-dev after T1876).
  - First install will use T1876's engine (tested on a 4096-byte virtual disk first), with an owner inbox question before shrinking macOS. Mac side proceeds in parallel on items 1 and 2 (ESP boot bundle + T261 stage-1 selector on rougeos/aura).
