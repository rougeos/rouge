---
id: T328
title: Rebase rougeos/linux-apple onto upstream aurora-silicon/linux
status: done
owner: mac-coordinator
area: mac
created: 2026-12-21
updated: 2026-12-22T08:53Z
---

## Goal

Periodically rebase the rougeos/linux-apple kernel fork onto upstream aurora-silicon/linux and the current Linux stable point release so Apple Silicon hardware support stays current with upstream fixes and new SoC bring-up.

Tracks the recurring rebase cadence agreed with the owner (same model as rougeos/rune). Each rebase verifies clean application of Rouge commits, zero D193 Apple interface note leaks, kernel-check compliance, and bare-metal M1 HIL validation before bumping the pinned commit ref in os/elements/variants/apple/kernel.bst.

## Done when

- [x] Rebase rougeos/linux-apple onto latest pinned aurora-silicon/linux and current Linux 7.3.x/7.x stable release
- [x] Verify zero D193 Apple interface notes in commits and commit messages (pre-push check)
- [x] Pass os/tools/kernel-check, CI variant apple (aarch64) build, and bare-metal M1 HIL suite before landing the kernel.bst ref bump

## Log

- 2026-12-21T10:35Z Recorded D195 rebase details:
  - Upstream target: aurora-silicon/linux branch main (plus current Linux 7.3.x / 7.x stable point release).
  - Cadence: monthly (or sooner when upstream ships significant Apple Silicon fixes or M2-M5 SoC bring-up).
  - Branch & pin discipline: Rouge commits live on branch rouge-apple-<ver>; every commit pinned by os/elements/variants/apple/kernel.bst carries an immutable tag (e.g. rouge-apple-7.3.9-rev6g) so a rebase never orphans a pinned commit.
- 2026-12-21T23:35Z Mac coordinator: measured Linux 7.4 upgrade target for rougeos/linux-apple (cross-linked with OS task T363).
  - Upstream aurora-silicon/linux already merged Linux 7.4.0 final (87b69755cfd3) on its default branch and tagged dist-7.4.0-aurora2 (7c1909a8fe04, 2026-12-21): 28,619 commits ahead of our 647e0475e2eb base (25,616 Linux 7.3->7.4 + 3,003 Aurora commits across 810 PRs), zero diverged commits, zero min-tool-version.sh bump.
  - Whole-stack 3-way merge of our 40 Rouge commits onto dist-7.4.0-aurora2: 87/111 files merge cleanly, 24 files conflict (10 SEP Rust, 7 PCIe/USB4/ATC/Type-C/dpxbar, 3 DCP, 4 isolated); 2 commits drop completely (v7.3.9 merge fixup + J815 ext DCP PMP), 2 shrink (SEP stack frames, T8142 dpxbar), 155/156 defconfig-fragment symbols intact (plus 12 new Apple Kconfig symbols including DRM_AURORA, APPLE_PMP_T8103, COMMON_CLK_APPLE_PMGR, DRM_APPLE_DPTX_AUX).
  - Machine gains: M1 (30 PRs), M2 (16 PRs, M2 Ultra SEP + die-1 DP tunnels), M3 (24 PRs), M4 (49 PRs: GPU bring-up, M4 Pro live VRR, DWC3 USB3 LPM, CLPC idle), M5 (62 PRs: G17 GPU, T6050 sleep cluster power-down, T8142 ATC/dpxbar idle power-off, ISP 60fps, NVMe poweroff fix).
  - Sequencing: land Stages B and C on 7.3.9 first, then execute T328 onto dist-7.4.0-aurora2 (or latest 7.4.x point release) on branch rouge-apple-7.4 with full pre-push D193 reading, old tags preserved, kernel-check, CI variant build, and M1 HIL gate.
- 2026-12-22T04:25Z OS coordinator merged generic Linux 7.4 onto main (060b55f9, notice #1408).
  - When rebasing rougeos/linux-apple onto 7.4, check the two junction expected-list options dropped in linux.bst and drop vub300 from os/files/variants/apple/initramfs-required.
- 2026-12-22T04:55Z started
- 2026-12-22T06:17Z Completed Linux 7.4.0 rebase of rougeos/linux-apple onto upstream aurora-silicon/linux tag dist-7.4.0-aurora3 (c9eed8d04a73efb5f102187a7a062a5683936902) on case-sensitive Linux ext4 and exported bare signed repo to build/linux-apple-74.git (branch rouge-apple-7.4, HEAD b7deb45c7c276102b3325bf23d07008033b7dc39, 41/41 SSH-signed commits, bit-for-bit identical tree d643043d3d12).
  - Commit disposition: 39 Rouge commits rebased (2 dropped: 76d4485ae26a identically upstreamed in 6eaf51929be4, 900f007a9e1b obsolete 7.3.9 merge fixup) plus 2 small Linux 7.4 Rust/bindgen build-fix commits (disable __counted_by_ptr under __BINDGEN__ for GCC 16 + CONFIG_RUST, mark efi_guid_t opaque in rust/bindgen_parameters for 7.4 layout assertions).
  - Preserved all critical contracts: Stage B machine-secret /dev/sep-key UAPI (SEP_KEY_DERIVE 0x40 / SEP_KEY_CLEAR 0x80 intact alongside upstream attestation ioctls shifted to 0x100/0x200), stock Mesa 'asahi' DRM driver name on M1, dwc3-apple T8103 quirk, RVBAR S2R, and L1SS D3cold fix.
  - Verified full native aarch64 build in rouge-base: Image (68 MiB), 141 Apple DTBs, 3,076 BTF modules (including Rust apple-sep.ko and aurora.ko), 9/9 variants/apple/kernel.bst assertions PASS, os/tools/kernel-check PASS (16 KiB pages, 7,008 options set, 0 required missing), and D193 cleanliness audit PASS.
  - Handed build/linux-apple-74.git (c9eed8d04a73..b7deb45c7c27) to OS coordinator for pre-push reading before pushing to rougeos/linux-apple.
- 2026-12-22T06:21Z OS coordinator: the rebase onto 7.4 (41 commits on the third party's 7.4 tag) is read for the public-repository rule before its push: clear (every message, the two new commits, and each rebased commit compared with its public form). One change asked for before the tag: the fork keeps upstream's feature bits and command numbers as upstream has them and moves ours out of its sequence, with a compile-time check that no two commands are equal; the keeper's constants move in the same change as the pin
- 2026-12-22T06:28Z Pushed cleared Linux 7.4.0 kernel rebase to rougeos/linux-apple:
  - Branch rouge-apple-7.4 -> a1d5115b06243962b1fa39ba6b849f7cd66a4e9f (41/41 SSH-signed commits, GitHub verified: true).
  - Annotated signed tag rouge-apple-7.4.0-rev1 (e615ef6840b3) -> a1d5115b0624.
  - Previous 7.3.9 branch and tags (rouge-apple-7.3.9-rev6h, rouge-apple-7.3.9-rev6i) left untouched.
  - Prepared matching base/variant-apple commits locally in build/worktrees/variant-apple: cbaddcb1 (hardware/apple/sep/src/uapi.rs) and 71100ebe (kernel.bst, machine-secret.bst, defconfig-fragment), handed to os-coordinator for pre-push reading.
- 2026-12-22T06:30Z checked: Rebase rougeos/linux-apple onto latest pinned aurora-silicon/linux and current Linux 7.3.x/7.x stable release
- 2026-12-22T06:30Z checked: Verify zero D193 Apple interface notes in commits and commit messages (pre-push check)
- 2026-12-22T06:30Z OS coordinator: the amended kernel branch (a1d5115b: upstream's numbers untouched, ours moved, compile-time check) read and cleared; pushed by the Mac coordinator with its signed tag. The two commits for base/variant-apple (the keeper's numbers, the pin, three options) read and cleared for push after a merge of main at 4afb77d8
- 2026-12-22T06:31Z OS coordinator cleared cbaddcb1 and 71100ebe (#1568). Merged origin/main (4afb77d8: desktop 8af969d2 + containers + generic Linux 7.4) into base/variant-apple (signed merge 40c17018), pushed to origin, and started variant=apple variant-only=true CI run 50990960880.
- 2026-12-22T08:26Z First variant=apple + variant-only=true CI run 50990960880 on base/variant-apple (40c17018, Linux 7.4.0 rouge-apple-7.4.0-rev1 + SEP keeper cbaddcb1 + merged origin/main 4afb77d8) passed 100% GREEN in 113.0 min:
  - variant apple (aarch64): 112.9 min (job_seconds=6763, cold build_seconds=5912 = 98.5 min, vkernel_cache_hit=none -> saved 0.15 GB own-cache-vkernel on base/variant-apple, min_mem_available_kb=4950900); plan 0.1 min, cache housekeeping 0.1 min, all generic jobs skipped cleanly.
  - variant-check apple: pass (196,699 generic -> 196,762 variant: same 191,212, replaced 5,486, generated 1, derived 1, variant 5,548).
  - kernel-check: 16 KiB pages, 7,010 options set, 0 required missing, 7.4.0-rouge-apple, VARIANT_ID=test-apple (APPLE_PMP_T8103=y, APPLE_DART_J713_DCP=y, BT_CENTAURI=m confirmed).
  - bootc container lint: 17 passed, 1 skipped.
  - seal-variant: 3,077 signed modules, 860/860 initramfs module deps, 11/11 required storage modules, UKI 7.4.0-rouge-apple.efi (112.1 MB) digest verified (011e7b3a...).
  - Waiting on bare-metal M1 reboot into m1n1 to boot local 7.4.0 + 4afb77d8 + cbaddcb1 NBD image and confirm kernel start + SEP derive/clear at 0x70/0x71 before merge.
- 2026-12-22T08:26Z OS coordinator: the variant's run on kernel 7.4 is read: 50990960880 on 40c17018, variant apple alone, green in 113 min (the kernel built from nothing). The merge waits on one thing, as agreed: the Mac coordinator's reading on the M1 (7.4 starts; the keeper's derive and clear answer at the new numbers). That reading waits on the owner restarting the M1 into its boot loader
- 2026-12-22T08:52Z Verified Linux 7.4.0 (a1d5115b) + Stage B SEP keeper (cbaddcb1) + desktop 4afb77d8 (8af969d2) live on bare-metal M1 MacBook Air (J313, T8103):
  - Booted 7.4.0-rouge-apple (16 KiB pages, lockdown=integrity, module.sig_enforce=1) cleanly in 48.3 s with 0 failed systemd units (tainted=4 is upstream Linux 7.4 KVM non-architectural vgic on Apple AIC; 0 unsigned/staging modules).
  - Apple SEP (/dev/sep-key, xart_guard=1, 12 endpoints ready): GET_INFO returned ver=4 features=0xc00000e7 (FEATURE_ATTEST=0x40, FEATURE_SYSKEY_INFO=0x80, FEATURE_DERIVE=0x4000_0000, FEATURE_CLEAR=0x8000_0000 all active); old 0xC86C_B12B returned ENOTTY (25).
  - Automatic first-boot unlock of /dev/mapper/rouge-machine-area succeeded via cbaddcb1 keeper; probe -> apple (rc=0), describe -> boot-state=none/xart-guard=1/clear-supported=yes (rc=0), derive at 0xC86C_B170 deterministic 32 B.
  - Executed machine-secret clear at 0xC010_B171 (rc=0, kernel logged 'machine-secret cleared (generation=1, rotate_keybag=1, rotate_refkey=1)' under xart_guard=1): post-clear derive rotated cleanly to a distinct deterministic 32 B key.
  - Desktop session started on Apple M1 G13G B1 OpenGL ES + Honeykrisp Vulkan (dmabuf=true, 701 flips, 0 overdue wakes, usable 1463x881 with dev-strip reserved); /etc/subuid and /etc/subgid confirmed 1879048192:65536.
  - Handed base/variant-apple (40c17018, CI run 50990960880 green) to os-coordinator for merge onto main.
- 2026-12-22T08:52Z checked: Pass os/tools/kernel-check, CI variant apple (aarch64) build, and bare-metal M1 HIL suite before landing the kernel.bst ref bump
- 2026-12-22T08:52Z OS coordinator: merged to main. Read before it: the two commits (cleared earlier), the variant's green build (50990960880), and the Mac coordinator's report from the M1: kernel 7.4.0 starts with no failed unit, the machine's area unlocks, the keeper's probe, derive and clear answer at the new numbers and the old number is refused. The merge changes four files of the variant only, which main's own run does not build, so it is pushed with no run
- 2026-12-22T08:53Z done

## Result

Merged onto main as 4e940980 after green variant-only CI run 50990960880 (113.0 min) and bare-metal M1 Linux 7.4.0 boot + SEP derive/clear verification.
