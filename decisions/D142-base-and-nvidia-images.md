---
id: D142
title: A base image and an Nvidia image, built and released together; small hardware differences by detection in every image
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D160, D428]
refines: [D137]
specs:
  - specs/28-hardware-profiles.md
---

# D142: A base image and an Nvidia image, built and released together

On x86_64 there are two images: the base, and an Nvidia image that is the base plus Nvidia's driver. Both are built from the same commit in the same run, sealed and signed each on its own, and released only together. Every other hardware difference found so far is small enough to ship in every image and to be switched on by detecting the machine.

**Status:** decided on 2026-12-15 by the owner, on a condition that a survey then found to be met (see below). The Nvidia image is not built yet: what exists is Nvidia's open driver working in the lab's TEST image on one machine.

## Context

[D137](D137-hardware-profiles.md) set the direction of one image with a profile per machine, with large parts such as Nvidia's driver delivered as signed additions to the machines that need them. When the Nvidia work started, the owner questioned the addition:

> "the problem of an add-on is that updates won't be delivered with the base image... This might be a lot of extra complexity. Depending on how many of these we have, we might want to just have a different image."

A driver delivered apart from the kernel it was built for can fall out of step with it. That is the failure Nvidia users on Linux know from other distributions.

## Options considered

Compared in [specs/28-hardware-profiles.md](../specs/28-hardware-profiles.md) section 7, with "updated as one signed unit with the base" as the first criterion:

1. **Everything in every image, switched on by detection.** One image, but about 0.35 GB of proprietary files (about 1 GB with CUDA) on every machine, and Nvidia's licence terms applied to every copy.
2. **A separate Nvidia image, built and released with the base.** Two images per kernel build, each one signed unit.
3. **Signed system extensions selected at boot.** One base image, but a second artifact with its own delivery, its own signature check and its own way to fall out of step.
4. Other mechanisms (modules built on the machine, a package layer), which do not fit an immutable, verified image.

## The decision and why

The owner, once the question was how many such additions there would be:

> "If it's the only one to justify this, then another image with one extra layer is justified."

The survey ([28](../specs/28-hardware-profiles.md) sections 4 to 6) found that on x86_64 Nvidia's driver is the only hardware addition that is too large, too proprietary or too conflicting to sit in every image. Everything else realistic is already in the kernel tree and linux-firmware, or is small. One kernel build per architecture serves every realistic machine except Apple Silicon. So the condition is met and option 2 is taken.

The owner later dropped the "one extra layer" part as a requirement:

> "It's not that important to guarantee that the nvidia image is base image + 1. That's more of a build optimization so that we don't have to run two full parallel builds. Unless nvidia also affects the rest of the build."

BuildStream's cache already means that everything the two images share is built once; only the final assembly, the cut into layers, the sealing and the tests run once per image. Nvidia's files change a few generated files in the rest of the image (the kernel's module index and the library cache) and nothing else ([28](../specs/28-hardware-profiles.md) section 8.9).

What remains of D137: small differences (module options, quirks, power tuning, udev rules, small firmware) ship in every image and are applied when the machine's identifiers match. That is what a profile is.

## What it costs and what is not known

- **Twice the sealing, signing, publishing and testing** on x86_64, and a rule that neither image is released if either fails.
- **The count grows with kernel builds.** The number of images is the number of kernel builds times the number of large additions. Kernels built per processor level, one of the options under [D140](D140-fast-start-no-performance-left.md), would turn two images into six. That choice is open (Q119) and has to be made with this cost in view.
- **The survey's limits.** Several of its rows rest on press or memory and are marked so in the spec. A second large closed stack was looked for and not found; that is not proof that none exists.
- **Older Nvidia cards** (GTX 900 and 1000 series) are not covered by the open driver. A third image on Nvidia's closed 580 driver is possible and undecided (Q135).
- **Apple Silicon** needs another kernel and would be its own image whatever is decided here.
- **Not built or tested:** the Nvidia image itself, switching between the two images, the choice at install, graphics under a Wayland session, sleep and resume, Secure Boot enforcing, and aarch64. The lab proof covers the kernel modules, the firmware, a display through the driver and `nvidia-smi`, on one machine.
- **Nvidia's build is not yet reproducible:** its modules embed the build time and user. This must be fixed before the Nvidia files enter any image that the bit-for-bit check covers.
- **Nvidia's licence** allows redistribution of its unmodified binaries with the licence text; whether and where we publish them is the owner's question (Q135).

## Related

- Refines [D137](D137-hardware-profiles.md). Carries out [D13](D013-nvidia-day-one.md) (Nvidia on day one).
- [D141](D141-own-layer-cutting-tool.md): how images are cut into layers. Shared layers between the two images are welcome and not required.
- Detail: [specs/28-hardware-profiles.md](../specs/28-hardware-profiles.md).
