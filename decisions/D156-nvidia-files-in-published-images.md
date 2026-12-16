---
id: D156
title: Nvidia's proprietary driver files may be included in the images we publish
status: decided
date: 2026-12-16
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/28-hardware-profiles.md
---

# D156: Nvidia's proprietary driver files may be included in the images we publish

The images we publish may contain Nvidia's proprietary driver files (firmware, user-space libraries and tools), unmodified and with Nvidia's licence text. This covers the public lab image built from `main` and the two lab tags already published from the Nvidia work.

**Status:** decided on 2026-12-16 by the owner ("Yes. Include nvidia.").

## Context

Nvidia support from the first day is a requirement, and on x86_64 there is a base image and an Nvidia image ([D142](D142-base-and-nvidia-images.md)). Nvidia's kernel modules are open source and we build them against our kernel, but the driver does not work without files Nvidia ships only as binaries: firmware for the card, the user-space libraries, and tools such as `nvidia-smi`.

The lab machine takes its test image from a public registry. During the first proof of Nvidia's driver on that machine, two image tags containing those files were published. Publishing Nvidia's files under our name was a first, so it was put to the owner as tracker item Q135, and the Nvidia branch was not merged and stopped publishing until it was answered.

## Options considered

- **Publish them, unmodified and with the licence** (chosen).
- **Do not publish them:** the Nvidia image could then not be distributed as an image at all. The files would have to be fetched on each machine after install, which our sealed, signed, read-only OS has no place for ([D142](D142-base-and-nvidia-images.md), [28-hardware-profiles.md](../specs/28-hardware-profiles.md) section 7).
- **Keep the lab image private:** possible for testing, but it only postpones the question, since the product's Nvidia image needs the same files.

## Why this option

The owner answered yes to the orchestrator's recommendation and gave no further reason. The recommendation rested on:

- **Nvidia's licence provides for it,** as an agent read section 1.1(d) of the licence shipped with the driver: redistribution of the unmodified files together with the licence. That reading is in [28-hardware-profiles.md](../specs/28-hardware-profiles.md) section 9. It is an agent's reading, not legal advice.
- **Other distributions do the same** (Universal Blue publishes separate Nvidia images).
- **It unblocks the work:** merging the Nvidia branch, building the Nvidia image, and testing sleep on the lab machine with Nvidia's driver in place of the open-source one.

## Costs and consequences accepted

- **Closed binaries in something published under our name.** The OS is open source ([D139](D139-open-source-product-standard.md)); the Nvidia image contains files that are not.
- **The licence reading has not been checked by a lawyer.**
- **Every build of `main`** that produces an image with Nvidia's files publishes them again.

## Not decided here

Whether a third image is wanted for older cards on Nvidia's closed 580 driver (GTX 900 and 1000 series). The orchestrator's recommendation is not for now; it stays in the tracker under Q135.

## Links

- [28-hardware-profiles.md](../specs/28-hardware-profiles.md): the design, the licence terms as read, and the lab proof.
- [D142](D142-base-and-nvidia-images.md): a base image and an Nvidia image.
