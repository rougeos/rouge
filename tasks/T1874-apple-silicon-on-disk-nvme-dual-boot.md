---
id: T1874
title: Apple Silicon on-disk NVMe dual-boot install and T261 ESP boot bundle (M1 laptop)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-27
updated: 2026-12-30T19:20Z
---

## Goal

Owner direction (2026-12-26): start the plan to move the M1 laptop (M1 MacBook Air, j313) onto an on-disk NVMe install (dual-boot alongside macOS first, keeping macOS intact; standalone Rouge-only T474 follows after).

Build and verify the Apple Silicon on-disk UEFI boot chain and dual-boot NVMe install path:

- Stage-1 selector implementing the T261 contract (versioned boot-<seq>-<sha256_16>.bin bundles, pending-<seq> trial marker, PMU boot-error-count fallback, and /chosen/rouge,stage2-seq + rouge,stage2-skipped DT handoff, with safe proxy fallback).
- Reproducible BuildStream packaging of the Apple stage-2 ESP bundle (stage-2 loader + kernel DTBs + U-Boot) and /usr/lib/rouge/variants/apple/esp/manifest.toml wired to rouge/esp-pieces.bst.
- Dual-boot NVMe partition layout and install flow on 4096-byte logical-sector Apple NVMe (keeping macOS, iBootSystemContainer, and RecoveryOSContainer intact; adding 1 GiB FAT32 ESP, 4 KiB-sector btrfs root, and D426 swap placeholder) plus one-time macOS capture of factory ALS calibration into the SEP-backed machine area (T601).
- Bare-metal M1 laptop verification: self-booting UEFI chain (m1n1/aura -> U-Boot -> systemd-boot -> signed UKI), live rouge-update + rollback with esp-pieces, deep-sleep (s2idle), auto-brightness (T601), boot-kbd-internal, and stub-272.

## Done when

- [x] Package reproducible Apple stage-2 ESP bundle + manifest.toml + rouge/esp-pieces.bst in os/elements/variants/apple/ and pass CI variant-check + seal-image
- [x] Implement and unit-test T261 stage-1 selector (versioned bundle selection, SHA-256 verification, PMU error-count skip, /chosen/rouge,stage2-seq & rouge,stage2-skipped DT handoff) and verify both bundle/kernel crossings on real hardware
- [x] Agree 4096-byte-sector + given-partition dual-boot install path with os-coordinator and document the M1 laptop dual-boot install + one-time macOS ALS calibration capture steps
- [x] Install and boot Rouge from the M1 laptop internal NVMe alongside macOS, verifying UEFI boot, rouge-update + rollback, deep-sleep, T601 auto-brightness, boot-kbd-internal, and stub-272

## Log

- 2026-12-27T00:45Z Owner approved a public rougeos/aura fork (2026-12-26) for carrying our T261 stage-1 selector commits cleanly under GPLv2+MIT without putting GPL patches in rougeos/rouge (D122/D195). Created fork rougeos/aura.
- 2026-12-27T00:49Z Aligned with os-coordinator (#12328): OS opened T1876 (4096-byte logical sectors + given-partition install by PARTUUID, keeping existing ESP boot files and D426 swap placeholder, no partition-table write) and T1877 (signed Apple dev image publishing under rouge-dev after T1876).
  - First install will use T1876's engine (tested on a 4096-byte virtual disk first), with an owner inbox question before shrinking macOS. Mac side proceeds in parallel on items 1 and 2 (ESP boot bundle + T261 stage-1 selector on rougeos/aura).
- 2026-12-27T00:54Z Settled T1876 given-partition installer contract with os-coordinator (#12333):
  - ESP: 1 GiB FAT32, GPT type C12A7328-F81F-11D2-BA4B-00A0C93EC93B (only one on disk), >= 512 MiB free; Mac seeds only m1n1/boot-1-<sha256_16>.bin (nothing in EFI/BOOT, EFI/systemd, EFI/Linux/bootc, or loader/); hashed before and after.
  - Root: >= 23 GiB, GPT type B921B045-1DF0-41C3-AF44-4C6F280D3FAE (only one on disk), no filesystem on it.
  - Swap placeholder (D426): GPT type BC2FDF53-86F8-4C70-8013-660B36E36A98, empty, optional.
  - Invocation from USB system: rouge-install --follow NAME --into-esp ID --into-root ID [--into-swap ID] DISK (never writes partition table; probes Apple SEP machine-secret keeper automatically).
- 2026-12-27T00:57Z Audited aurora-silicon/u-boot 0a7f04607de6435dd3ccbd2a66d660b2daab7660 (164 non-merge commits above v2026.07): 0 RED, 5 WATCH; CONFIG_NO_NET=y, /chosen/rouge,stage2-seq and rouge,stage2-skipped preserved into EFI_DTB_TABLE_GUID. Safe to pin unpatched in variants/apple/u-boot.bst.
- 2026-12-27T01:24Z Implemented, independently reviewed (PASS, D195 clean), signed, tagged, and pushed T261 Stage-1 selector + Stage-2 FDT cell handoff to rougeos/aura:
  - Tag rouge-aura-t261-rev1 (3be6029f0c8d8c7238ae3d17eeeadd0f7786b516) on branch rouge-t261-selector (2 signed commits: 9347cef kboot_rouge FDT u32 cells + 3be6029 T261 bounded/fallible versioned ESP bundle selector).
  - Verified: 31/31 Rust tests, ASan+UBSan kboot_rouge host suite, 7/7 byte-for-byte rouge-esp-pieces interop checks, and all 3 bare-metal aarch64 builds (Stage-1 LAB_PROXY=1/0 vital 0x071e60, Stage-2 ESP_STAGE2=1 vital 0x10dab8, all within 0x120000 cap).
  - Next: package variants/apple/aura-stage2.bst + esp-bundle.bst in BuildStream and run local sandbox build + CI.
- 2026-12-27T01:46Z Built variants/apple/u-boot.bst (14 s) and variants/apple/aura-stage2.bst (1m44s, 31/31 Rust tests + kboot_rouge host test + bare-metal Stage-2 build + verify-logo) locally in BuildStream sandbox; own-elements check PASS.
  - Pushed branch mac/esp-bundle (20f5f6ee9) with u-boot.bst, aura-stage2.bst, esp-bundle.bst (wired to rouge/esp-pieces.bst and stack.bst), allowed-paths, and hardware/apple/docs/uboot-audit.md. Dispatched warm base.yml variant=apple variant-only=true CI run 52039979708.
- 2026-12-27T02:10Z checked: Package reproducible Apple stage-2 ESP bundle + manifest.toml + rouge/esp-pieces.bst in os/elements/variants/apple/ and pass CI variant-check + seal-image
- 2026-12-27T02:10Z mac/esp-bundle (20f5f6ee91) passed base.yml variant=apple variant-only=true CI run 52039979708 green in 22.8 min (lint sources 1.1 min, variant apple aarch64 22.4 min):
  - variant-check apple: pass; service-check users: pass; bootc container lint: 17/17 pass; initramfs-check: pass.
  - seal-image + rouge-esp-pieces check passed: esp_piece=m1n1 bundle dc07763e023bc4ef5a32dd39190f5ec3a417e49f28f48d195b2fac20c461abef 14760725 apple (14.08 MiB <= 32 MiB cap).
  - Handed mac/esp-bundle (20f5f6ee91) to os-coordinator for D186 merge onto main.
- 2026-12-27T02:11Z The start-up bundle for the Mac (20f5f6ee9) is read and accepted by the OS coordinator. It lands together with the eighth joint branch.
- 2026-12-27T02:11Z os-coordinator (#12492) read and accepted mac/esp-bundle (20f5f6ee9) for merge onto main alongside base/joint-8. Noted T261 rule: any future change to kernel DTBs, aura, or u-boot changes bundle.bin and must be flagged in hand-over for os/files/update/steps until 1.0. T1876 is running 4096-byte virtual disk trials now.
- 2026-12-27T03:58Z mac/esp-bundle (20f5f6ee9) landed on main in ac4e2031b (CI run 52047068637); removed merged worktree and branch. Standing by for T1876 (4096-byte sectors + given-partition rouge-install).
- 2026-12-27T05:21Z OS T1876 (base/install-parts 3eb3c8b8b, run 52059647869, test I15) passed green on 4096-byte sectors beside another OS's partitions (table never written, m1n1/vendorfw preserved across power cuts + update + rollback). Landing in joint-10, followed by T1877 (signed Apple image from main).
  - Plan caveats carried forward: full arm64 4096-byte virtual-disk rehearsal first, re-resolve disk path after each reboot, keep a raw ESP backup before the first live try, and obtain explicit owner yes in Tasks inbox before touching the M1 internal NVMe.
- 2026-12-27T10:09Z checked: Agree 4096-byte-sector + given-partition dual-boot install path with os-coordinator and document the M1 laptop dual-boot install + one-time macOS ALS calibration capture steps
- 2026-12-27T10:09Z Completed arm64 4096-byte logical-sector virtual-disk rehearsal of T1876 and documented the Apple Silicon dual-boot NVMe procedure (hardware/apple/docs/dual-boot-nvme.md):
  - Built bare Stage-1 aura binary from rougeos/aura tag rouge-aura-t261-rev1 (835,584 bytes, verified logos) and verified fill_stage1_config.py (--stage2-path m1n1).
  - Rehearsed rouge-install --follow ghcr.io/rougeos/rouge-dev:apple --from-self --into-esp --into-root --into-swap on a 4096-byte-sector arm64 NVMe virtual disk under Apple Silicon HVF mimicking the M1 layout (Apple ISC, macOS APFS, APFS boot stub, 1 GiB FAT32 ESP pre-seeded with m1n1/boot-1-*.bin + vendorfw/firmware.cpio, 23 GiB arm64 root, 1 GiB D426 swap placeholder, Apple RecoveryOS) using main run 52084267186 image-aarch64:
  - Whole-disk-name confirmation refused (non-zero exit, 0 bytes changed).
  - Confirmed root-partition install succeeded; 100% of bytes outside ESP/root (GPT tables, ISC, APFS, stub, D426 swap, RecoveryOS) and both seeded ESP files stayed bit-for-bit identical.
  - Standalone UEFI boot from the installed 4096-byte NVMe disk with fresh efivars (zero NVRAM BootOrder) and fresh swtpm reached multi-user with 0 failed units, composefs verity active, /boot mounted on the ESP, rouge-machine-area active, zram0-only swap (D426 placeholder untouched), and 100% of non-Rouge disk bytes + seeded ESP files still bit-for-bit identical.
  - Ready to send the owner Tasks inbox confirmation once T1877 lands and publishes the first signed ghcr.io/rougeos/rouge-dev:apple image from main.
- 2026-12-28T05:43Z Owner answered T2074 (D449 on main): dedicated image names per hardware kind, with ghcr.io/rougeos/rouge-apple-dev first (tags latest and plain version). os-coordinator (#14939) is wiring it into the seventeenth joint branch (including lines 202/249 of hardware/apple/docs/dual-boot-nvme.md) and will publish the first signed rouge-apple-dev image (T1877) right after.
- 2026-12-28T16:09Z First signed public Apple Silicon development image published (os-coordinator #16376, run 52310679686, T1877): ghcr.io/rougeos/rouge-apple-dev:latest = 1.20261228.7974 (digest sha256:d665a73d0087..., firmware check passed across 2004 files, self-boot verified, follows its own name). Requested second publication after the twentieth joint branch (carrying rev8) so morning M1 NVMe install can immediately verify live rouge-update and rouge-update back (T1877 item 3).
- 2026-12-28T21:12Z Second signed Apple Silicon development image published (os-coordinator #17227, run 52366575987, main c679471ad): ghcr.io/rougeos/rouge-apple-dev:1.20261228.8253 (rouge-apple-7.4.0-rev8, desktop 64 with sign-in screen, dock, launcher, Settings, Bluetooth menu, T1796 Mac Command key, T2252 Bluetooth service, rouge-audio-dsp idle fix). Both 1.20261228.7974 and 1.20261228.8253 are live for NVMe install + live rouge-update/rollback verification.
- 2026-12-29T08:30Z Completed macOS preparation on the M1 laptop: shrank the macOS APFS container cleanly to free 185.0 GB of contiguous space for Rouge and captured the light sensor's factory data locally (T601/T474). Awaiting reboot into the boot stub proxy to create the three Rouge GPT partitions, seed the 1.20261228.7974 Stage-2 bundle, run rouge-install, and prepare the configured Stage-1 boot object.
- 2026-12-29T08:58Z Installed ghcr.io/rougeos/rouge-apple-dev:1.20261228.7974 onto the M1 laptop internal NVMe (nvme0n1p5 1 GiB FAT32 ESP with seeded Stage-2 bundle + raw ESP backup, nvme0n1p6 155.3 GiB btrfs root, nvme0n1p7 16 GiB D426 swap placeholder; all four Apple partitions untouched; SEP check passed; installed in 62 s with 2048 MiB metadata room). Staged configured Stage-1 boot object (--window-ms 3000) on the ESP and powered off cleanly for the one-time 1TR kmutil configure-boot step.
- 2026-12-30T05:34Z Published signed D476-key Apple dev release ghcr.io/rougeos/rouge-apple-dev:1.20261230.9724 (latest, sha256:946c3ab5cea0d17866572875a0177aa6209d9c05540306b86c8096336086682c; CI run 52677125616 100% green: rev9 + T474 Phase 3a + T600 Phase 2 + Image 29). Waiting for the M1 laptop to wake up to perform the T2294 signing-key cutover, verify rev9 first-boot SEP + auto-brightness + T474 auto-mode, and run live rouge-update / rouge-update back.
- 2026-12-30T07:18Z Booted the M1 laptop natively from internal NVMe onto signed D476-key image 1.20261229.9471 (Image 28 + 7.4.0-rouge-apple rev9 + T474 Phase 3a + T600 Phase 2):
  - Verified T2294 old-key refusal before cutover, then staged and booted 1.20261229.9471 cleanly with 0 failed systemd units and stage2-seq incremented to 2.
  - Verified rev9 first-boot SEP keybag provisioning succeeded cleanly, all 5 SEP device nodes online, rouge-machine-area and rouge-accounts active, graphical sign-in working, Wi-Fi persisted across reboots, T601 auto-brightness live, T474 offline Recovery auto-mode verified, T600 Phase 2 DSP active at -30.00 dB, and rootless Podman initialized on 16 KiB arm64 pages.
  - Remaining on T1874: live rouge-update to the next signed image and rouge-update back verification once the owner is hands-off on the laptop.
- 2026-12-30T08:49Z Published signed Image 30 Apple dev image ghcr.io/rougeos/rouge-apple-dev:1.20261230.9839 / :latest (sha256:cd3ffebfc5fc8d21509dd82946050b05a6e300c091861b445bf11283a1cec2f3, CI run 52710163387 100% green in 30.6 min) and staged it on the M1 laptop via plain zero-argument rouge-update in 13 s (verified against baked-in D476 policy, zero overrides). Ready for reboot + rouge-update back verification once the owner gives the OK.
- 2026-12-30T13:15Z Published signed Image 31 + rev10 + T2766 + T2767 Apple dev image ghcr.io/rougeos/rouge-apple-dev:1.20261230.10080 / :latest (sha256:2159d04150ecfc14dec72fa0c893177dc90d6219038360a997a62d6952e08a6a, CI run 52733453107 100% green in 148.8 min) and staging on the M1 laptop via plain rouge-update; cleaned up merged mac/kernel-rev10-ane branch/worktree/caches.
- 2026-12-30T19:20Z checked: Implement and unit-test T261 stage-1 selector (versioned bundle selection, SHA-256 verification, PMU error-count skip, /chosen/rouge,stage2-seq & rouge,stage2-skipped DT handoff) and verify both bundle/kernel crossings on real hardware
- 2026-12-30T19:20Z checked: Install and boot Rouge from the M1 laptop internal NVMe alongside macOS, verifying UEFI boot, rouge-update + rollback, deep-sleep, T601 auto-brightness, boot-kbd-internal, and stub-272
- 2026-12-30T19:20Z Verified full live OTA update, rollback, and return round-trip on the M1 laptop internal NVMe (62 s total across two native reboots):
  - Booted 1.20261230.10080 (Image 31 + rev10 + T2766 + T2767) in 17 s after plain 14 s staging.
  - Ran rouge-update back -> reboot (~21 s): cleanly booted 1.20261229.9471 with 0 failed units and Set aside: 1.20261230.10080.
  - Ran rouge-update --again -> reboot (~21 s, zero re-download): cleanly returned to 1.20261230.10080 with Set aside: nothing and Kept to go back to: 1.20261229.9471.
  - All T1874 criteria (T261 ESP boot bundle & stage2-seq crossing, 4096-byte dual-boot install, native UEFI boot, live rouge-update + back + --again, deep-sleep, T601 auto-brightness, boot-kbd-internal, stub-272) verified live on bare metal.
- 2026-12-30T19:20Z done
