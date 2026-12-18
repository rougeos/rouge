---
id: T211
title: Hardware variants of the image: what the Mac hardware work builds on
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T22:41Z
---

## Goal

Brick 4 of the plan (specs/os-plan.md): another workstream will add Mac hardware support on top of our images. What it needs from the OS part: a written, working way to make a hardware variant of the image (its own kernel configuration or patches, drivers, firmware, boot chain), built from the same commit as the base image and tested the same way. The Nvidia image (D142, spec 28) is the one worked example today. Open until the owner says which Macs come first (Apple Silicon, or Intel Macs with a T2 chip): Apple Silicon would add a start-up chain that is not UEFI firmware from the vendor and, as far as the coordinator knows, a kernel with 16 KiB pages, which every part of our image that assumes 4 KiB pages must survive (to be checked, not assumed).

## Done when

- [ ] The owner has said which Mac hardware comes first and where that work lives
- [ ] A guide in os/docs: how a hardware variant is added, with the Nvidia image as the worked example and a skeleton that builds
- [ ] If Apple Silicon: the aarch64 image boots with a 16 KiB page kernel in a VM, or each thing that breaks is listed
