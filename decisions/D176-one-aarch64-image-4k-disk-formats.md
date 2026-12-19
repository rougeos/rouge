---
id: D176
title: One aarch64 image for 4 KiB and 16 KiB page kernels; disk formats use 4 KiB blocks everywhere
status: decided
date: 2026-12-19
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
specs: [36, 28]
---

# D176: One aarch64 image for 4 KiB and 16 KiB page kernels; disk formats use 4 KiB blocks everywhere

Rouge has one aarch64 user space. A machine family that needs a kernel with another page size, Apple Silicon first, is a hardware variant of it: its own kernel, modules and firmware, everything else shared. So that one disk layout can be read by both kinds of kernel, every file system we make uses 4 KiB blocks, said explicitly and not left to a tool's default.

**Status:** decided on 2026-12-19 by the orchestrator (the coordinator of the base system), from a measurement. The owner can reverse it.

## Context

Apple Silicon Macs need a Linux kernel built with 16 KiB pages: their IOMMU works only with that size. Every other aarch64 machine we target (virtual machines, ARM PCs and boards) runs a 4 KiB kernel. The work on Mac hardware is a separate project that builds on our image, and it needed to know whether it builds on the same image as everyone else or on an image line of its own.

## Options considered

1. **A separate image line for 16 KiB machines.** A second aarch64 user space, built and tested apart.
2. **One image line, the kernel as the only difference.** The same user space under either kernel.

## Why

The second option was tried and it works (task T211, [spec 36](../specs/36-page-sizes.md)). Our aarch64 test image, unchanged except for a kernel built with 16 KiB pages and its modules, starts and passes the same checks as under its own 4 KiB kernel: start-up, the root file system with its integrity checks, the TPM-sealed machine area, account folders, Flatpak apps, compressed memory swap, containers, module signing. Every program in the image is linked so that any page size up to 64 KiB can load it. The same image was then started under two kernels built by the Mac hardware project. A second image line would double the builds and the tests for no gain that was found.

One image line holds only if a disk written under one kernel can be read under the other. A 4 KiB kernel refuses a btrfs file system with 16 KiB sectors, while a 16 KiB kernel reads 4 KiB sectors; the read-only image format and the integrity trees have the same constraint. So 4 KiB is the only size both accept. The tools already made 4 KiB by default; they now say so explicitly, so that a changed default cannot silently make disks that half of the machines cannot read.

## Costs and accepted consequences

- On a 16 KiB kernel, btrfs works on 4 KiB sectors through its support for sectors smaller than a page. That path is newer and less used than the ordinary one. It passed what we ran; it has not run for long, and not on Apple hardware outside a virtual machine.
- A 16 KiB kernel cannot run 32-bit ARM programs, and its huge pages are 32 MiB instead of 2 MiB, which can make some programs hold more memory. Not measured.
- Apps that bundle an allocator built for 4 KiB pages crash on a 16 KiB kernel. This is each app's own build, known from other distributions; it will need a place in the app compatibility work.
- A kernel of another project must carry what our user space needs from a kernel. A list of those options and a tool that checks a kernel against it are kept in the tree (`os/tools/kernel-check`).

## Supersedes and superseded by

Nothing. It applies the hardware variants of [spec 28](../specs/28-hardware-profiles.md) to Apple Silicon.

## Where the detail lives

[Spec 36](../specs/36-page-sizes.md) has what was run and each result. [os/docs/another-kernel.md](../os/docs/another-kernel.md) is the guide to starting our image under another kernel.
