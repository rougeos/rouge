---
id: T604
title: Apple Silicon user4k + FEAT_LRCPC + FEX support for x86/x86_64 apps on 16 KiB kernel
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T17:47Z
---

## Goal

Evaluate and enable per-process 4K page size emulation (user4k, #7725) and Rosetta CPU features (FEAT_LRCPC) in our 16 KiB Apple Silicon kernel, paired with FEX userspace integration, so x86 and x86_64 Linux apps and containers run natively without a VM.

Coordinate with os-coordinator on container/Flatpak execution boundaries (D400, spec 36).

## Done when

- [ ] user4k and FEAT_LRCPC kernel config impact measured (security surface, memory overhead, stability) and approved with os-coordinator
- [ ] FEX userspace element packaged cleanly for the Apple Silicon variant
- [ ] Native x86_64 test binary runs cleanly on bare-metal 16 KiB M1 kernel

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T03:46Z Noted from T597 rebase prep: CONFIG_ARM64_USER4K_EXPERIMENTAL defaults to y on 16K/48-bit VA+PA builds in Aurora Beta; we will explicitly disable it in our Apple defconfig-fragment until T604 is reviewed and approved with os-coordinator. FEAT_LRCPC is auto-detected via HWCAP_LRCPC/ILRCPC/LRCPC3; Apple TSO requires CONFIG_ARM64_MEMORY_MODEL_CONTROL=y.
- 2026-12-23T13:38Z Completed evaluation of CONFIG_ARM64_USER4K_EXPERIMENTAL, CONFIG_ARM64_MEMORY_MODEL_CONTROL (Apple TSO), and FEAT_LRCPC against pinned rouge-apple-7.4-rev2:
  - FEAT_LRCPC (HWCAP_LRCPC / ILRCPC / LRCPC3): mainline arm64, already unconditionally active.
  - CONFIG_ARM64_MEMORY_MODEL_CONTROL (Apple TSO): zero extra context-switch cost (ACTLR_STATE already enabled); recommended for the next kernel batch alongside a small concurrency fix (upstream reporting deferred to the owner's call).
  - CONFIG_ARM64_USER4K_EXPERIMENTAL: recommended to stay disabled due to ~120+ out-of-tree core MM commits, unconditional wired RAM and 16 KiB hot-path overhead, and a private non-upstream ABI not used by FEX or Flatpak; pursue native 16 KiB FEX plus KVM 4K fallback instead.
- 2026-12-23T13:42Z Coordinator (os): the 4 KiB pages option stays off. The x86 memory order option goes in the next kernel batch with the fix for it; no batch only for it.
- 2026-12-23T16:05Z Prepared local SSH-signed kernel commit 8b174cf9ae74 on rouge-apple-7.4-rev3 (unpushed) and enabled CONFIG_ARM64_MEMORY_MODEL_CONTROL=y on mac/t840-kernel-rev3 (keeping CONFIG_ARM64_USER4K_EXPERIMENTAL disabled):
  - Fixed arch_prctl_mem_model_get/set ACTLR_EL1 preemption safety, added ISB barriers in has_apple_tso(), and cleared ACTLR_APPLE_TSO in KVM reset_actlr()
  - Verified all three C files compile cleanly with 0 warnings under the arm64 16 KiB + TSO config; sent to os-coordinator for pre-push review
- 2026-12-23T17:47Z rouge-apple-7.4.0-rev3 (8b174cf9ae74 TSO concurrency/barrier/KVM fix + CONFIG_ARM64_MEMORY_MODEL_CONTROL=y, CONFIG_ARM64_USER4K_EXPERIMENTAL off) passed cold variant=apple CI run 51381760279 GREEN in 62m 16s; handed to os-coordinator for merge onto main.
