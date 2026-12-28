---
id: T1949
title: Track, audit, and integrate upstream aurora-silicon commits (kernel, bootloader, and Mesa)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-27
updated: 2026-12-27T10:39Z
---

## Goal

Keep Rouge's Apple Silicon stack current with upstream aurora-silicon commits (linux, aura, u-boot, and mesa) on a regular cadence, with full commit-by-commit security and backdoor audits documented under hardware/apple/docs/kernel-audit/ before pinning any new revision.

Owner guidance (2026-12-26): "Let's make sure we keep up with upstream aurora commits too. There might be useful things in there."

Current status as of 2026-12-26:
- aurora-silicon/aura (f4270ab6c6) and aurora-silicon/u-boot (0a7f04607d) are already at upstream HEAD.
- aurora-silicon/linux is 1,570 commits ahead of our audited base (0039090a6437), including Wi-Fi (brcmfmac OOB and race fixes), SEP deep-sleep, Thunderbolt PM, fan/thermal, and GPU/display updates.
- aurora-silicon/mesa (aurora-wip) also has active AGX compiler and performance commits worth evaluating for M1/M5.

## Done when

- [x] Triage and classify upstream aurora-silicon/linux delta since 0039090a6437 (plus aurora-silicon/mesa aurora-wip highlights) for M1/M5 value, security fixes, and regressions
- [x] Complete full commit-by-commit security/backdoor audit of the target aurora-silicon/linux revision under hardware/apple/docs/kernel-audit/ (following the README.md checklist and D195 public-repo rules)
- [x] Rebase rougeos/linux-apple carried commits onto the audited upstream head, independently review before push, tag, and pass hosted Apple variant CI + bare-metal M1 verification
- [x] Evaluate whether aurora-silicon/mesa AGX compiler/driver improvements should be tracked or staged alongside freedesktop-sdk Mesa

## Log

- 2026-12-27T04:35Z checked: Triage and classify upstream aurora-silicon/linux delta since 0039090a6437 (plus aurora-silicon/mesa aurora-wip highlights) for M1/M5 value, security fixes, and regressions
- 2026-12-27T04:35Z checked: Complete full commit-by-commit security/backdoor audit of the target aurora-silicon/linux revision under hardware/apple/docs/kernel-audit/ (following the README.md checklist and D195 public-repo rules)
- 2026-12-27T04:35Z Completed full triage and commit-by-commit security/backdoor audit of aurora-silicon/linux 0039090a6437..9a4bffc4757b (1,570 total / 926 non-merge commits, 1,311 files, 0 binary files) into hardware/apple/docs/kernel-audit/7.4.0-aurora-20261227.md and updated README.md:
  - 0 RED, 0 new YELLOW, 3 Kconfig watch notes (CONFIG_APPLE_SEP_XART_APFS default y; relocated APPLE_MCC/APPLE_CLUSTER_PWRGATE/RUST_DRM_SCHED symbols; opt-in CRYPTO_WKDM_APPLE/ZRAM_BACKEND_WKDM).
  - High-value M1/M5 updates: 25+ drm/asahi hardening fixes, drm/aurora lockless CLPC fast path + batched VM_BIND + 2 MiB PTE_CONT, 38 brcmfmac security/stability fixes (PNO OOB, flowring/fweh/fwvid/btcoex/p2p UAFs), 28 Thunderbolt/USB4 fixes, SEP hardening, DCP HDR/cursor/s2idle fixes, Apple WKDM hardware compression, ~35 core net/bt/exfat fixes.
  - Mapped all 46 carried Rouge commits (13 clean, 33 overlap/rename) and evaluated aurora-silicon/mesa (aurora-wip 27.0.0-devel AGX/AGX3 compiler/Vulkan gains vs freedesktop-sdk Mesa 26.2.8).
- 2026-12-27T05:49Z Rebased all 46 carried Rouge commits plus the uclamp_min/schedutil v2 fix (47 commits total) onto audited upstream Aurora HEAD 9a4bffc4757b (rouge-apple-7.4-rev6 in /var/tmp/t1949-audit/work).
  - Verified all 178 Kconfig symbols in defconfig-fragment resolve with zero missing or renamed symbols.
  - Independent pre-push and D195 reviewer returned PASS across all 47 commits (zero D195 issues, zero agent attribution, clean Rust/C split-file adaptations).
  - Standing by for cloud uclamp-v2 verification run 52057675184 and M1 A/B verification before signing, tagging, and cloud-building rouge-apple-7.4.0-rev6.
- 2026-12-27T07:18Z OS coordinator accepted rouge-apple-7.4-rev6 (4bfad53855) after pre-push review.
  - Signed tag rouge-apple-7.4.0-rev6 and branch rouge-apple-7.4-rev6 pushed to rougeos/linux-apple.
  - Pushed branch mac/kernel-rev6 (6f7ed5c57) pinning os/elements/variants/apple/kernel.bst and adding the uclamp_min schedutil fix row to os/docs/upstream.md.
  - Dispatched cloud Apple variant CI run 52074141309 (base.yml variant=apple variant-only=true); once green, will run bare-metal M1 verification (boot, sleep/wake, Wi-Fi, sound, Touch ID) before hand-over for joint-11.
- 2026-12-27T08:53Z checked: Rebase rougeos/linux-apple carried commits onto the audited upstream head, independently review before push, tag, and pass hosted Apple variant CI + bare-metal M1 verification
- 2026-12-27T08:53Z Cloud Apple CI run 52081489139 (mac/kernel-rev6 dc173427d2) passed 100% green in 19.8 min, and bare-metal M1 verification passed across start, s2idle sleep/wake, Wi-Fi/BT, sound/DSP, Touch ID/SEP, and GPU/display. Handed over to OS coordinator for joint-11 (flagged DTB/bundle.bin change for T261).
- 2026-12-27T09:01Z checked: Evaluate whether aurora-silicon/mesa AGX compiler/driver improvements should be tracked or staged alongside freedesktop-sdk Mesa
- 2026-12-27T09:01Z Evaluated aurora-silicon/mesa (aurora-wip 27.0.0-devel) against freedesktop-sdk-26.08.6 (Mesa 26.2.8):
  - M1 (G13G, AGX2): stay on freedesktop-sdk Mesa 26.2.8 with drm/asahi ("asahi"). Upstream Mesa already delivers full OpenGL/Vulkan/RustiCL and preserves Flathub Flatpak GPU acceleration; only ~2% of recent aurora-wip commits specifically target G13/G14, while aurora-wip churns rapidly (~50 commits / 2 days).
  - M5 (G17G, AGX3): aurora-silicon/mesa is a hard requirement (both AGX3 agx3c ISA and drm/aurora v2 UAPI) until upstream Mesa merges AGX3 + drm/aurora.
  - Packaging path when M5 GPU bring-up starts: vm/mesa-default.bst is a leaf runtime dep in rouge/system.bst, so an Apple-variant mesa element can be staged via a dedicated OS variant-check seam without patching freedesktop-sdk or losing its public cache, keeping M1/M2 on drm/asahi and M3-M6 on drm/aurora (plus a companion Flatpak GL extension if needed).
  - Decision: keep M1 on freedesktop-sdk Mesa for now, review aurora-silicon/mesa and upstream Mesa merges on the regular kernel-rebase cadence, and open a dedicated M5 Mesa task when M5 GPU bring-up begins.
- 2026-12-27T10:39Z rouge-apple-7.4.0-rev6 (dc173427d2) landed on main in f7dd48d36 (joined Apple variant run 52084418528 green; 16 KiB pages, variant-check pass, 7.4.0-rouge-apple). Deleted merged branch mac/kernel-rev6 and cleaned up /var/tmp/t1949-audit.
- 2026-12-27T10:39Z done

## Result

Audited all 926 non-merge upstream aurora-silicon/linux commits (0039090a6437..9a4bffc4757b, 0 RED, 0 new YELLOW) under hardware/apple/docs/kernel-audit/7.4.0-aurora-20261227.md (ac34f86d0), rebased 46 carried Rouge commits plus the uclamp_min/schedutil v2 fix onto 9a4bffc4757b as signed tag rouge-apple-7.4.0-rev6 (4bfad53855), verified on hosted Apple CI (52081489139, 52084418528) and bare-metal M1, landed on main (f7dd48d36), and evaluated aurora-silicon/mesa (stay on freedesktop-sdk Mesa 26.2.8 for M1; stage Apple Mesa element when M5 AGX3 GPU bring-up begins).
