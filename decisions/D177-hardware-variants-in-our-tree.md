---
id: D177
title: A hardware variant is a build option of our image, with its element files in our tree and its sources in its own project
status: decided
date: 2026-12-19
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: [D186, D187, D193]
specs: [28, 36]
---

# D177: A hardware variant is a build option of our image, with its element files in our tree and its sources in its own project

A machine family that needs its own kernel, drivers or firmware is built as a variant of our image: a value of the build option `variant`, with its element files in a folder of its own in this repository (`os/elements/variants/<name>/`, `os/files/variants/<name>/`) and its source work in its own project, fetched by pinned ref. Our workflow builds it, checks it against the generic image, and seals it with the unchanged tools.

**Status:** decided on 2026-12-19 by the orchestrator (the coordinator of the base system), from a proposal with measurements (task T243). The owner can reverse it. Seven questions around it are the owner's and are open; they are listed at the end.

## Context

Support for Apple Silicon Macs is built by a separate project with its own coordinator, on top of our image ([D176](D176-one-aarch64-image-4k-disk-formats.md): one aarch64 user space, the kernel as the difference). Other machine families will follow. Each needs to know where its files go, how its image is built and what it may change, without the base system's coordinator in the loop for every step. The Nvidia image, the only variant so far, is a separate image element: that works because Nvidia's driver adds files and replaces none.

## Options considered

Where a variant's elements live:

1. **A folder in this repository for each variant, built by our workflow.** One build project and one cache; a change of ours that breaks a variant fails in the same run.
2. **A separate BuildStream project in the other repository, with ours as a junction.** The other project changes everything of its own without us and replaces our kernel by overriding an element.
3. **A mix: the element files and the image here, everything that is development there.** As the first, but the folder holds only element files, small configuration and the variant's list of allowed paths.

How a variant is selected: a build option, or a separate top-level image element for each variant as Nvidia has.

## Why

The third option, selected by a build option.

- **The cache.** Our built artifacts live in this repository's cache, which another repository cannot read, and we run no artifact server. A project that junctions ours would build every element of ours from cold, which is hours a run.
- **Breakage is seen at once.** With the variant in our workflow, a change of ours that breaks it fails before it lands. With a junction, the other project finds out when it moves its pin, perhaps weeks later.
- **Sealing stays in one place.** The signing keys are ours; a release would come back here in any form.
- **Our element names do not become an interface.** Overriding our kernel element from outside would make a rename of ours break another project.
- **An option, because a variant replaces the kernel.** The kernel sits under the element that the initramfs and the firmware list are built from. A separate image element can add to the image but cannot take our kernel out.
- **It costs the generic build nothing.** Measured: with the option and a first variant's conditionals in place, no cache key of the generic build moved (0 of 790 elements on aarch64, 0 of 801 on x86_64).

Development stays in the other project because that is where it is reviewed and tested, and because its history does not belong in ours.

## Costs and accepted consequences

- A variant's name appears in one conditional line in each of seven shared files. Those lines are the base system coordinator's to change, with the variant's coordinator.
- A variant's sources must be public: this repository and its CI are public, and a published kernel comes with its sources.
- A variant's kernel must be built our way (modules unsigned at build, an empty certificate slot, the relink kit), so that our sealing signs it.
- One more job in a run that builds a variant: about 23 minutes warm, about 97 minutes when its kernel changes (measured on the worked example).
- A check (`os/tools/variant-check`) holds the line on what a variant may touch: nothing of the generic image except the kernel's files and what is built from them, and its own files only under named paths.
- Starting a variant is not tested in CI: the hosted arm64 runners have no hardware virtualization. A start under a Mac's hypervisor is part of every change to a variant.
- The Nvidia image is not yet expressed in this form.

## Open, the owner's

Whether a variant's sources may be required to be public from the first day; who owns the variant folders and who merges them; the CI and cache budget for variants; firmware taken from another system's partition at install; a variant that replaces a shared library such as Mesa; signing keys for a variant; publishing a variant whose start is not tested in CI. They are in task T243.

## Supersedes and superseded by

Nothing. It gives the hardware variants of [spec 28](../specs/28-hardware-profiles.md) a form for variants that replace the kernel.

## Where the detail lives

- `os/docs/hardware-variant.md`: the guide for a project that brings a variant, with the worked example `pages16k` (our kernel's recipe with 16 KiB pages).
- [Spec 28](../specs/28-hardware-profiles.md), section 11.
- [Spec 36](../specs/36-page-sizes.md): page sizes.
