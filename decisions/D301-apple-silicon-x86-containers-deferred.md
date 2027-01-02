---
id: D301
title: Defer x86_64 container translation on Apple Silicon Macs
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D580]
refines:
  - D400
specs:
  - specs/37-containers.md
  - specs/00-vision.md
---

# D301 — Defer x86_64 container translation on Apple Silicon Macs

Apple Silicon Macs run ARM64 containers only for now. Translating x86 and x86_64 containers on the 16 KiB Apple Silicon kernel is deferred until containers on Macs are used in earnest, at which point the small on-demand 4 KiB KVM virtual machine with FEX will be taken up.

**Status** — Decided by the owner in T604 on 2026-12-26 UTC. On 2027-01-01 the owner took up the small virtual machine, for games and for containers ([D580](D580-one-small-machine-for-x86-programs-on-apple-silicon.md)); until it is built, this record says what a Mac does.

## Context

Rouge's Apple Silicon kernel uses 16 KiB memory pages (`CONFIG_ARM64_16K_PAGES=y`) to match Apple Silicon hardware and IOMMU requirements. Most x86 and x86_64 Linux binaries assume 4 KiB page granularity for `mmap` and `mprotect`, so fast user-space x86 translators such as FEX cannot run directly on a 16 KiB host kernel.

Two kernel-level alternatives were evaluated first in T604:
- **Apple TSO (`CONFIG_ARM64_MEMORY_MODEL_CONTROL=y`) and `FEAT_LRCPC`**: small, low-cost, and enabled in the Apple Silicon kernel.
- **Per-process 4 KiB emulation (`CONFIG_ARM64_USER4K_EXPERIMENTAL`)**: rejected because it carries over a hundred out-of-tree core memory-management commits, adds unconditional wired RAM and 16 KiB hot-path overhead, and exposes a private non-upstream ABI that neither FEX nor Flatpak uses.

That left two user-space options for running x86_64 containers on a 16 KiB Apple Silicon host, both measured on a MacBook Air with M1:
- **On-demand 4 KiB KVM microVM with FEX**: starts only when an x86 container runs (~0.5 s to first command, ~120 MB RAM while active and 0 MB when idle, ~40 MB added to the Apple variant image, ~1.4x native ARM on sustained compute, ~9–11x on short-lived compiler processes). Because [the product vision](../specs/00-vision.md) keeps virtual machines out of scope, adopting a hidden microVM required an owner decision.
- **Plain `qemu-x86_64-static` without a VM**: ~4.5 MB in the image and 0 MB idle RAM, but ~1.5x slower than FEX on compute and unable to run x86 binaries that rely on strict 4 KiB page semantics (especially 32-bit x86 programs).

## Options considered

T604 presented four options to the owner:

1. **Later**: ARM containers only for now, and take up the small 4 KiB KVM + FEX virtual machine when containers on Macs are used in earnest.
2. **Now, with the small virtual machine and FEX**: started only when an x86 container runs (~40 MB added to the Mac image).
3. **Now, with the plain translator (`qemu-user`)**: small and without a virtual machine, slower, and some programs fail to run.
4. **Never**: ARM containers only on a Mac.

## Why this option was chosen

The owner chose option 1:

> Later: ARM containers only for now, and the small virtual machine when containers on Macs are used in earnest

Most container images already publish native ARM64 builds that run at full speed on Apple Silicon, nothing on a Mac currently waits on x86 container translation, and the desktop and hardware support come first. Deferring avoids carrying ~40 MB of extra image payload and VM plumbing before real container workflows demand it, while keeping the measured design and Stage 1 FEX trial ready to resume.

## Consequences

- **ARM64 containers only on Apple Silicon for now.** Podman containers on Macs run native `linux/arm64` images; `CONFIG_ARM64_USER4K_EXPERIMENTAL` remains disabled and no VM runtime or translator ships in the Apple variant image today.
- **Clear path when reopened.** When x86_64 container translation is needed on Apple Silicon, work resumes with the on-demand 4 KiB KVM + FEX microVM design evaluated in T604 rather than `user4k` or `qemu-user`.
- **Stage 1 trial preserved.** The empirical measurements stay recorded in T604 and the standalone FEX BuildStream element trial stays preserved off `main` until needed.

This refines [D400](D400-containers-first-choices.md) for Apple Silicon and supersedes no earlier decision.

## Specification

See [Containers](../specs/37-containers.md) and [Product vision](../specs/00-vision.md).
