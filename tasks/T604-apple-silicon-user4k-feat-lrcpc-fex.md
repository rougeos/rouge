---
id: T604
title: Apple Silicon user4k + FEAT_LRCPC + FEX support for x86/x86_64 apps on 16 KiB kernel
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T13:38Z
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
- 2026-12-23T13:38Z Completed security, memory-overhead, and stability audit of CONFIG_ARM64_USER4K_EXPERIMENTAL and CONFIG_ARM64_MEMORY_MODEL_CONTROL (Apple TSO) + FEAT_LRCPC against pinned rouge-apple-7.4-rev2 (066e2f26b595 / Aurora Beta 0039090a6437):
  - FEAT_LRCPC (HWCAP_LRCPC / ILRCPC / LRCPC3): pure mainline arm64, already unconditionally active with zero out-of-tree patches.
  - CONFIG_ARM64_MEMORY_MODEL_CONTROL (Apple TSO, PR_SET_MEM_MODEL): 5 small commits, zero new context-switch cost because Rouge already enables CONFIG_ARM64_APPLE_X86_{FLAGS,FP} and CONFIG_ARM64_APPLE_FP_PRESERVE (which already select CONFIG_ARM64_ACTLR_STATE=y).
  - Concrete bug found in upstream Apple TSO: arch_prctl_mem_model_set() (arch/arm64/kernel/process.c:797-825) mutates thread.actlr and writes actlr_el1 without preempt_disable() or live read_sysreg(actlr_el1), racing actlr_thread_switch() and risking dropped TSO or stale TSO across execve(); has_apple_tso() (cpufeature_impdef.c:49-56) also omits isb().
  - Recommendation on TSO: ENABLE in next kernel batch with a small patch fixing the preempt_disable()/live-read/isb() race (matching sibling apple_x86_flags_set / apple_fp_preserve_set).
  - CONFIG_ARM64_USER4K_EXPERIMENTAL: ~120+ out-of-tree commits across ~140+ core kernel files (mm/user-subpage.c 2,649 LOC, 291 hooks in mm/memory.c, 40+ VM_BUG_ON assertions).
  - Key user4k risks & costs measured: (1) unprivileged system-wide TLB-flush DoS (cpu_set_mm_tg0 executes local_flush_tlb_all / tlbi vmalle1 on every 4K<->16K switch via unprivileged private prctl 0x41555001/0x41555003); (2) unconditional 0.195% wired RAM tax via global page_ext (32 MiB/16 GB, 64 MiB/32 GB, 128 MiB/64 GB) plus un-static-branched hot-path overhead on every 16 KiB fault/walk/switch and forced VA_BITS_48 (dropping 52-bit VA/LPA2); (3) private non-upstream prctl ABI not used/whitelisted by FEX or Flatpak/bwrap, GEM_USERPTR rejects non-16K-contiguous 4K allocations (-EFAULT), unconverted GUP/PUP paths return -EOPNOTSUPP.
  - Recommendation on user4k: HOLD / KEEP DISABLED (# CONFIG_ARM64_USER4K_EXPERIMENTAL is not set). Pursue native 16 KiB FEX (accelerated by TSO + FEAT_LRCPC + Apple x86 flags/FP) plus KVM 4K microVM fallback for 4K-only x86 binaries; ready to align verdict with os-coordinator.
