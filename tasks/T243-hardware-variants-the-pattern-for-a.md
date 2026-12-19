---
id: T243
title: Hardware variants: the pattern for a machine family's kernel, firmware and boot pieces as elements
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T05:06Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

A written, working way to add a machine family (its kernel, modules, firmware and boot pieces) as a hardware variant of the image, that another project can follow without the OS coordinator: the Mac hardware project is the first user

## Choice

Hardware variants (the Mac project builds on this). The technical form is chosen and its first stage is being built with a stand-in. Seven calls are yours; only 1 and 2 hold up the Mac kernel as an element in our builds. My lean is after each. (1) The Mac project's repository is private, ours and its CI are public, and a published image with a GPL kernel must come with its sources: may its kernel tree and patches (later also its enclave and fingerprint services) be made public, at least the pinned commits our elements fetch? Lean: yes. (2) May the Mac project's coordinator own folders in this repository (os/elements/variants/apple), and who merges them to main? Lean: it owns them, the OS coordinator merges when the variant's build is green, no new GitHub protection for now. (3) Budget: a second arm64 kernel costs about an hour of runner per kernel change and a few GB of paid cache. Lean: build the variant on every push to main from the cache (minutes), the kernel only when it changes. (4) May the installer take Apple's firmware from the Mac's own macOS partition at install time, as Asahi does, never redistributed by us? Lean: yes. (5) May the Apple image carry a different Mesa (the Mac project's fork) than the shared one, and where would its Flatpak graphics extension be published? Lean: decide later, when it is needed. (6) Is a variant image sealed with the product's keys, as the Nvidia image is? Lean: yes, same keys. (7) May a variant be published when our CI builds, checks and seals it but only the hardware project's own tests show it starts (CI has no Apple hardware and cannot boot a 16 KiB kernel)? Lean: yes for dev and test images; a release needs a recorded start on hardware.

## Done when

- [ ] Options for where a variant's elements live and how a variant image is selected and built, with a recommendation, read and chosen by the coordinator before anything is built
- [ ] The chosen form works: a variant image with a kernel that is not ours is built by the same workflow, sealed, and started in a VM; the Nvidia image is expressed the same way or the difference is explained
- [ ] A guide (os/docs/hardware-variant.md) that the Mac project's coordinator can follow with its own list of elements, and its answer that it could
- [ ] What a variant may not change (the shared user space, disk formats, the sealing chain) is written and checked by a lint

## Log

- 2026-12-19T04:58Z started
- 2026-12-19T04:59Z started
- 2026-12-19T04:59Z Read D176, spec 36, 28, sealing.md, another-kernel.md, base.yml, the Nvidia elements and the Mac project's note; next: measure with bst show which cache keys move for each way of selecting a variant
- 2026-12-19T05:04Z Measured with bst show (no build): a new project option 'variant' with a variant kernel, a variant stack and a variant-id under conditionals moves 0 of 790 (aarch64) and 0 of 801 (x86_64) cache keys for the default build; the variant build changes only system, initial-scripts, initramfs, firmware and the oci/ stacks and images. Nvidia as a value of the same option moves only oci/ elements (none cached). Adding an option to project.conf does move the workflow's own GitHub cache entry names (FDSDK_KEY hashes project.conf): to be fixed in the same change. BuildStream 2.8.2 junction overrides can replace any element of ours. The Mac project's repository is private.
- 2026-12-19T05:05Z Proposal written (build/variants/proposal.md, not tracked). Recommends: elements in os/elements/variants/<name>/ owned by the other project, sources fetched by pinned ref from its repository; a 'variant' project option (0 keys moved, measured); built, sealed, published by our workflow with the product; a lint on layerkeep's owner maps; Nvidia in the same form later (no cached element moves). Seven stages; stage 1 (their kernel as an element, a dispatch-built TEST image) is blocked on their kernel sources being public. Seven questions for the owner. Waiting for the coordinator to choose the form.
- 2026-12-19T05:06Z Coordinator: read the proposal (build/variants/proposal.md, working material). Form chosen: a variant's element files in os/elements/variants/NAME and os/files/variants/NAME, its sources elsewhere by pinned ref; a project option 'variant' (default generic), measured to move no cache key of the generic build; built, linted and sealed by our workflow; a lint on the owner map enforces what a variant may touch; the Nvidia image re-expressed later. Stage 1 is built now with a stand-in variant that needs nobody's sources: our own kernel with 16 KiB pages. The seven questions that are the owner's are in the inbox; only the first two hold the Mac project's own kernel as an element
- 2026-12-19T05:06Z asked: Hardware variants (the Mac project builds on this). The technical form is chosen and its first stage is being built with a stand-in. Seven calls are yours; only 1 and 2 hold up the Mac kernel as an element in our builds. My lean is after each. (1) The Mac project's repository is private, ours and its CI are public, and a published image with a GPL kernel must come with its sources: may its kernel tree and patches (later also its enclave and fingerprint services) be made public, at least the pinned commits our elements fetch? Lean: yes. (2) May the Mac project's coordinator own folders in this repository (os/elements/variants/apple), and who merges them to main? Lean: it owns them, the OS coordinator merges when the variant's build is green, no new GitHub protection for now. (3) Budget: a second arm64 kernel costs about an hour of runner per kernel change and a few GB of paid cache. Lean: build the variant on every push to main from the cache (minutes), the kernel only when it changes. (4) May the installer take Apple's firmware from the Mac's own macOS partition at install time, as Asahi does, never redistributed by us? Lean: yes. (5) May the Apple image carry a different Mesa (the Mac project's fork) than the shared one, and where would its Flatpak graphics extension be published? Lean: decide later, when it is needed. (6) Is a variant image sealed with the product's keys, as the Nvidia image is? Lean: yes, same keys. (7) May a variant be published when our CI builds, checks and seals it but only the hardware project's own tests show it starts (CI has no Apple hardware and cannot boot a 16 KiB kernel)? Lean: yes for dev and test images; a release needs a recorded start on hardware.
