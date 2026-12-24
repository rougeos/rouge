---
id: D186
title: "Hardware variants: the Mac project's kernel sources become public, its coordinator owns its folders here, Apple's firmware is taken from the Mac at install, and a variant is sealed with the product's keys"
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D187, D193]
refines: [D177]
specs:
  - specs/28-hardware-profiles.md
  - specs/36-page-sizes.md
---

# D186: Hardware variants: four calls of the owner's

Four things that the pattern for hardware variants ([D177](D177-hardware-variants-in-our-tree.md)) left to the owner are decided:

1. The Mac project's kernel tree and patches may be made public.
2. The Mac project's coordinator owns its folders in this repository; the coordinator of the base system merges them into `main` when the variant's build is green.
3. The installer may take Apple's firmware from the Mac's own macOS partition at install time, as Asahi Linux does. We never redistribute it.
4. A variant image is sealed with the product's keys, as the Nvidia image is.

**Status:** decided on 2026-12-21 by the owner, answering task T243. Three further calls from the same question are not decided: the owner asked what two of them meant and why the third was needed, and they are asked again in plainer words on the same task.

## The decision, in the owner's words

The question listed seven calls. The owner's answer, whole:

> "1. Yes, we can make it public. 2. Yes. 3. Why do we need a 2nd arm kernel? 4. Sure. 5. No idea what that means. 6. Yes. 7. No idea what you mean by that."

The numbers in that answer are the question's: 1 is the sources, 2 the folders, 4 the firmware, 6 the keys. In this record they are items 1 to 4 above.

## Context

A hardware variant is a build option of our image: its element files live in our tree, its sources in its own project ([D177](D177-hardware-variants-in-our-tree.md)). Apple Silicon is the first, worked on by a separate project with its own coordinator. That project's repository is private; ours, and our builds, are public.

## The four calls, each with what was asked and why it mattered

The reasons below are the ones the coordinator of the base system gave with each lean. The owner agreed to each without adding a reason.

- **The sources public.** Our elements fetch a variant's kernel by a pinned commit, from public builds, so the commit must be reachable without a secret. And a published image that contains a kernel under the GPL must come with that kernel's sources. The question also named, for later, the Mac project's enclave and fingerprint services; the owner's "we can make it public" was given to the question as a whole, and when those are published is the Mac project's to arrange with the owner.
- **Who owns the folders.** The variant's files (`os/elements/variants/apple`, `os/files/variants/apple`) are written by the people who know the hardware. The lean, now decided: the Mac project's coordinator owns them, the base system's coordinator merges when the variant's build is green, and no new protection is set up on GitHub for now. The rule that delegated agents do not push to `main` is unchanged.
- **Apple's firmware.** Some of a Mac's devices need firmware that Apple ships inside macOS and that nobody else may redistribute. Asahi Linux's installer copies it from the Mac's own macOS partition at install time. We do the same: the firmware never passes through our builds, our images or our servers.
- **The keys.** A variant image is a product image for one family of machines. It is sealed like the others, with the same keys, as the Nvidia image already is. (No release key exists yet: every image today is sealed with TEST keys.)

## What it costs

- The Mac project's kernel work becomes public before it is finished.
- The base system's coordinator reads and merges changes to files it did not write and cannot start on hardware in CI.
- An install on a Mac needs its macOS partition present and readable at install time.
- A fault in a variant's build is sealed with the same keys as every other image, so a variant gets the same checks before sealing as the others ([os/docs/hardware-variant.md](../os/docs/hardware-variant.md)).

## Not decided here

Decided since, the same day: [D187](D187-two-arm64-kernels.md).

Asked again on task T243, in plainer words:

- whether the Mac's kernel is a second arm64 kernel beside ours or the one kernel for every arm64 machine (the owner: "Why do we need a 2nd arm kernel?");
- whether a variant image may be published for development when only the hardware project's own tests show that it starts;
- a different graphics library for the Mac image and its Flatpak graphics extension: left until it is needed.

## Links

- The pattern: [D177](D177-hardware-variants-in-our-tree.md) and [specs/28-hardware-profiles.md](../specs/28-hardware-profiles.md), section 11; the guide: [os/docs/hardware-variant.md](../os/docs/hardware-variant.md).
- One aarch64 image for both page sizes: [D176](D176-one-aarch64-image-4k-disk-formats.md), [specs/36-page-sizes.md](../specs/36-page-sizes.md).
- Board task T243.
