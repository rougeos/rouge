---
id: T328
title: Rebase rougeos/linux-apple onto upstream aurora-silicon/linux
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-21
updated: 2026-12-22T04:55Z
---

## Goal

Periodically rebase the rougeos/linux-apple kernel fork onto upstream aurora-silicon/linux and the current Linux stable point release so Apple Silicon hardware support stays current with upstream fixes and new SoC bring-up.

Tracks the recurring rebase cadence agreed with the owner (same model as rougeos/rune). Each rebase verifies clean application of Rouge commits, zero D193 Apple interface note leaks, kernel-check compliance, and bare-metal M1 HIL validation before bumping the pinned commit ref in os/elements/variants/apple/kernel.bst.

## Done when

- [ ] Rebase rougeos/linux-apple onto latest pinned aurora-silicon/linux and current Linux 7.3.x/7.x stable release
- [ ] Verify zero D193 Apple interface notes in commits and commit messages (pre-push check)
- [ ] Pass os/tools/kernel-check, CI variant apple (aarch64) build, and bare-metal M1 HIL suite before landing the kernel.bst ref bump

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
