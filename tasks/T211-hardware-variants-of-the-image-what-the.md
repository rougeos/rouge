---
id: T211
title: Hardware variants of the image: what the Mac hardware work builds on
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T22:49Z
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
