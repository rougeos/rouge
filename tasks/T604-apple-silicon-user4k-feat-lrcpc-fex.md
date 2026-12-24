---
id: T604
title: Apple Silicon user4k + FEAT_LRCPC + FEX support for x86/x86_64 apps on 16 KiB kernel
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-24T04:44Z
---

## Goal

Evaluate and enable per-process 4K page size emulation (user4k, #7725) and Rosetta CPU features (FEAT_LRCPC) in our 16 KiB Apple Silicon kernel, paired with FEX userspace integration, so x86 and x86_64 Linux apps and containers run natively without a VM.

Coordinate with os-coordinator on container/Flatpak execution boundaries (D400, spec 36).

## Done when

- [x] user4k and FEAT_LRCPC kernel config impact measured (security surface, memory overhead, stability) and approved with os-coordinator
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
- 2026-12-24T00:46Z checked: user4k and FEAT_LRCPC kernel config impact measured (security surface, memory overhead, stability) and approved with os-coordinator
- 2026-12-24T00:58Z Completed FEX-Emu 16 KiB architecture study (FEX-2612.1, MIT):
  - Upstream FEX-Emu cannot execute x86/x86_64 binaries directly on a 16 KiB arm64 host kernel without user4k (4 KiB mmap/ELF/SMC assumptions; upstream wontfix). Since CONFIG_ARM64_USER4K_EXPERIMENTAL stays disabled, direct host-kernel FEX on 16 KiB is not viable.
  - Recommended path aligned with D400/D409 and D176: Stage 1 packages FEX-2612.1 (MIT + permissive submodules, Clang 22/LLD/CMake/Ninja already in fdsdk 26.08, -DBUILD_FEXCONFIG=False) and verifies host KVM + 4 KiB guest boot on bare-metal M1; Stage 2 runs FEX inside an unprivileged per-user 4 KiB KVM microVM (libkrun + minimal 4 KiB arm64 guest kernel) for linux/amd64 Podman containers (FEX_ROOTFS='', zero host binfmt_misc root surface, zero x86 RootFS blobs in the OS image).
  - Next: verify /dev/kvm on bare-metal M1 and align Stage 1/2 shared vs variant packaging with os-coordinator once T600, T601, and T841/T842 clear.
- 2026-12-24T00:59Z Verified live bare-metal M1 (7.4.0-rouge-apple): /dev/kvm is present (0666 root:kvm), CONFIG_KVM=y builtin, VHE mode initialized successfully (36-bit IPA), confirming hardware KVM readiness for the Stage 2 4 KiB microVM FEX path.
- 2026-12-24T02:37Z Coordinator (os): FEX's element is shared by all arm64 machines and not part of the Mac variant, since the same program runs without a virtual machine on a 4 KiB kernel. It is in no image yet.
  - The trial may go on, with our own arm64 kernel as the guest's.
  - Containers in a small virtual machine are the owner's decision: the vision has them out of scope. The question is put when the trial has figures for start, memory, speed, the project folder and size.
- 2026-12-24T02:37Z Aligned T604 placement and Stage 1/2 trial criteria with os-coordinator (#9193):
  - Shared arm64 element (not variants/apple/), built for aarch64 only, and kept out of every image stack until Stage 2 is decided.
  - No second guest kernel: reuse Rouge's own generic 4 KiB arm64 kernel (already built and signed by us) to boot any 4 KiB guest.
  - Stage 1 trial (ordered after T600/T603/T601): prove FEX first with no VM on a generic 4 KiB arm64 image running a linux/amd64 Podman container, then measure the six owner-decision figures on bare-metal M1 (cold/warm first x86 command & VM RAM at rest/under 1 container; one real build workload vs arm64; project-folder small-file cost & D409 single container engine; FEX with vs without Apple TSO inside KVM; image size delta; and a one-line comparison against plain qemu-user on 16 KiB with no VM).
  - /dev/kvm access policy (currently 0666) stays untouched for os-coordinator to handle separately.
- 2026-12-24T04:06Z Completed Stage 1 standalone FEX-2612.1 BuildStream element and 4 KiB aarch64 x86_64 smoke test on local branch mac/t604-fex-stage1 (commit 20121b679, unpushed; outside all image stacks per #9193):
  - os/elements/rouge/fex.bst: pins FEX-2612.1 (MIT) and 6 minimal permissive submodules (jemalloc_glibc, rpmalloc, unordered_dense, range-v3, drm-headers, cpp-optparse; zero GPL/LGPL; uses freedesktop-sdk fmtlib, xxhash, Clang 22 + LLD); strips binfmt.d drop-ins and ships zero x86 RootFS blobs.
  - Built offline in 3m 46s warm (11.51 MiB runtime: FEX 4.4M, FEXOfflineCompiler 3.4M, libFEXCore.so 3.0M, helpers; 11 license texts under /usr/share/licenses/fex-emu/).
  - Verified live on 4 KiB aarch64 Linux inside bwrap over the freedesktop-sdk runtime root (FEX_ROOTFS=''): executed a static x86_64 ELF invoking uname/write/exit_group -> 'FEX-x86_64-smoke-OK: Linux x86_64', exit 42.
  - Next (after T601 lands): run the 4 KiB Podman linux/amd64 container trial, then collect the six bare-metal M1 KVM 4 KiB guest + plain qemu-user comparison measurements requested in #9193.
- 2026-12-24T04:44Z Measured FEX-2612.1 vs qemu-x86_64-static on real dynamic x86_64 Alpine 3.21 rootfs (4 KiB arm64 VM and 16 KiB bare-metal M1):
  - 4 KiB arm64 (rouge-base, real x86_64 Alpine 3.21 dynamic busybox, FEX_ROOTFS=/amd64-root):
  - FEX-2612.1 cold uname -a: 79 ms (Linux ... #FEX-2612.1 ... x86_64 Linux).
  - 64 MiB sha256sum in x86_64 Alpine busybox: FEX-2612.1 779 ms vs qemu-x86_64-static 2,119 ms (FEX is 2.72x faster on sustained scalar CPU).
  - 16 KiB bare-metal M1 (7.4.0-rouge-apple, PAGESIZE=16384, plain qemu-x86_64-static with zero VM, temp files cleaned up immediately):
  - Cold uname -a: 24 ms (x86_64 Linux).
  - 64 MiB sha256sum in x86_64 Alpine busybox: 906 ms (vs 255 ms native arm64 sha256sum; zero VM overhead, zero guest kernel, zero /dev/kvm).
  - Tradeoff vs FEX-in-4K-microVM: ~2.7x slower CPU JIT and lacks 4 KiB sub-page mmap/mprotect fidelity for strict x86/32-bit binaries, but needs no VM at all.
