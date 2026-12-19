---
id: T211
title: Hardware variants of the image: what the Mac hardware work builds on
status: in-progress
owner: pages16k agent
area: os
created: 2026-12-18
updated: 2026-12-18T23:21Z
waiting: the owner
---

## Goal

Brick 4 of the plan (specs/os-plan.md): another workstream will add Mac hardware support on top of our images. What it needs from the OS part: a written, working way to make a hardware variant of the image (its own kernel configuration or patches, drivers, firmware, boot chain), built from the same commit as the base image and tested the same way. The Nvidia image (D142, spec 28) is the one worked example today. Open until the owner says which Macs come first (Apple Silicon, or Intel Macs with a T2 chip): Apple Silicon would add a start-up chain that is not UEFI firmware from the vendor and, as far as the coordinator knows, a kernel with 16 KiB pages, which every part of our image that assumes 4 KiB pages must survive (to be checked, not assumed).

## Choice

The plan (specs/os-plan.md) has a brick for the Mac hardware work: a written, working way to add a machine family's kernel, drivers and firmware on top of our image. To build the right thing I need to know which Macs come first. Apple Silicon Macs start through their own boot chain and, as far as I know, need a kernel with 16 KiB memory pages, so the first job there is to prove our aarch64 image survives that. Intel Macs with a T2 chip are ordinary x86_64 UEFI machines with patched drivers, much closer to what the Nvidia image already does. Which comes first?

1. Apple Silicon Macs first
2. Intel Macs (T2) first
3. Both, Apple Silicon first
4. Not yet: write the general guide from the Nvidia example and wait

## Done when

- [ ] The owner has said which Mac hardware comes first and where that work lives
- [ ] A guide in os/docs: how a hardware variant is added, with the Nvidia image as the worked example and a skeleton that builds
- [ ] If Apple Silicon: the aarch64 image boots with a 16 KiB page kernel in a VM, or each thing that breaks is listed

## Log

- 2026-12-18T22:43Z asked: The plan (specs/os-plan.md) has a brick for the Mac hardware work: a written, working way to add a machine family's kernel, drivers and firmware on top of our image. To build the right thing I need to know which Macs come first. Apple Silicon Macs start through their own boot chain and, as far as I know, need a kernel with 16 KiB memory pages, so the first job there is to prove our aarch64 image survives that. Intel Macs with a T2 chip are ordinary x86_64 UEFI machines with patched drivers, much closer to what the Nvidia image already does. Which comes first? (1: Apple Silicon Macs first; 2: Intel Macs (T2) first; 3: Both, Apple Silicon first; 4: Not yet: write the general guide from the Nvidia example and wait)
- 2026-12-18T22:49Z The owner, 2026-12-18: the Mac hardware work is a separate project with its own coordinator (another harness), in the organization's rouge-mac repository; the OS coordinator may leave it notes as files there. Read from that project's README (read only): it targets Apple Silicon, the 13-inch M5 MacBook Air first, with a kernel from the Apple maintainers' tree at 7.5 or newer, tested today in VMs on another distribution's userland, not yet started natively. So the answer to 'which Macs first' is Apple Silicon. A note was left for its coordinator with what our image offers and five things that will not fit as they are, to be confirmed: no TPM on a Mac (our measured start-up and the sealed machine area assume one), 16 KiB pages, the start-up chain and device trees, the kernel tree, Mesa; and asking in what form it wants to consume our OS. First step on our side, not waiting for the reply: our aarch64 image under a 16 KiB page kernel in QEMU
- 2026-12-18T22:49Z unblocked
- 2026-12-18T23:07Z started
- 2026-12-18T23:07Z assigned: pages16k agent
- 2026-12-18T23:07Z started
- 2026-12-18T23:07Z The Mac hardware coordinator is reachable on the agents' message system; the note's short form was sent there (what our image offers, five expected mismatches, the question of the form it wants to consume). First step started with an agent: our aarch64 image under a 16 KiB page kernel, in QEMU on the Mac first, then the test suite in CI on a branch if it starts; and whether one aarch64 image can serve both page sizes with only the kernel differing
- 2026-12-18T23:08Z Started: plan (a) local first. Kernel 7.3.8 from kernel.org (checksum matches the published list), built in OrbStack rouge-base with the element's own config steps plus ARM64_16K_PAGES, sealed with our seal-image (relink kit recorded from this build) over the rouge-test image of base run 50328970116, installed with make-disk-subvol, started under QEMU HVF on the Mac.
- 2026-12-18T23:09Z Coordinator added: test first composefs/erofs+fs-verity, btrfs 4K sectors (subpage), account folders, zram, jemalloc; and write the kernel swap (image + kernel + modules -> sealed disk) as one reusable script under build/pages16k/tools/, with the list of kernel options and arguments our user space needs, and check whether our aarch64 UKI embeds a device tree. Kernel build started (OrbStack rouge-base, heavy lock, nice 19).
- 2026-12-18T23:09Z The Mac coordinator answered (its claims, not verified here): 16 KiB pages mandatory; no TPM, its Secure Enclave stack would seal instead, behind an interface with backends (TPM, enclave, none); firmware, U-Boot's UEFI, systemd-boot and a unified kernel image work, but the image must embed no device tree (the firmware supplies it) and an update must rebuild a boot stage on the ESP when device trees change; Apple's firmware files are extracted per machine at install into a file on the ESP and loaded early; its kernel is a 7.3.9-based tree with 27 patches, no out-of-tree modules, needing Clang, Rust and bindgen to build; the GPU needs a forked Mesa plus a Flatpak GL extension, as Nvidia does. Its order of needs: the 16 KiB test; an aarch64 dev disk it can start under its own kernel in QEMU and Apple's Virtualization framework; the written variant pattern. Acted on: the 16 KiB agent also writes 'our image with another kernel and modules tree' as one script, with the kernel options and arguments our start-up needs; the dev image agent (T216) makes the key travel on the disk and says what happens with no TPM. To agree with the Mac coordinator before anything is built: the per-machine firmware file read from the ESP (unsigned input) and the step after an update
- 2026-12-18T23:12Z Coordinator: the Mac project's kernel (7.3.9-based, 16 KiB, 161 modules) copied read-only into build/pages16k/mac-kernel for a second run of the swap script after ours; the script must check a kernel's config against our required options first, and drop lockdown=integrity and module.sig_enforce=1 for a foreign kernel; confirm how the root partition is found without root=.
- 2026-12-18T23:12Z The Mac coordinator gave read-only paths to its built kernel and modules, and found by its own reading that its kernel lacks erofs, fs-verity, btrfs ACLs and zram's zstd backend. Sent it a first list of what our start-up needs from a kernel, read from our aarch64 kernel's configuration in the Mac VM (root and verification; user folders and memory; sandboxes and containers; and our lockdown and module-signature arguments, which a foreign kernel's modules will not pass). It agreed to design with us the confined loader for per-machine firmware and the start-time unit that refreshes the boot stage after an update. The 16 KiB agent may read those paths and uses that kernel as the second input to its script, after its own result
- 2026-12-18T23:21Z Image config read: the only config differences of a 16 KiB build from the image's 4 KiB one, besides the toolchain strings, follow from the page size (COMPAT 32-bit off, 4 levels of tables, max order 11, DRM_XE, MSHV_ROOT and Meson SM drop out). ELF survey of the whole test image: 3391 ELF files, all LOAD segments aligned to 64 KiB, none a 16 KiB kernel cannot map; no jemalloc or tcmalloc anywhere; freedesktop-sdk has no jemalloc element. Kernel source: btrfs refuses sectors larger than the page without BTRFS_EXPERIMENTAL (off in fdsdk), erofs refuses blocks larger than the page, fs-verity blocks must be <= page and <= fs block: so 4 KiB everywhere is the one layout both kernels read.
