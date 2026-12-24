---
id: D187
title: "Two arm64 kernels: ours for arm64 machines in general, the Mac project's for Macs; a Mac image for development may be published on the hardware project's own start tests"
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D177, D186]
specs:
  - specs/28-hardware-profiles.md
  - specs/36-page-sizes.md
---

# D187: Two arm64 kernels, and publishing a Mac image for development

The arm64 image keeps its own kernel, with 4 KiB pages, for arm64 machines in general. Macs get the Mac project's kernel, with 16 KiB pages and Apple's drivers, as a hardware variant. A Mac image for development may be published once the Mac project's own tests show that it starts. For the graphics library, the owner prefers one newer version for everyone over a copy for the Mac alone, if one is available.

**Status:** decided on 2026-12-21 by the owner, answering task T243 a second time. It completes [D186](D186-hardware-variants-the-owners-calls.md), whose three open calls these are. How a start on Apple hardware is checked automatically is open ([Q173](../specs/open-questions.md)).

## The decision, in the owner's words

The three calls were put again in plain words, with two options. The owner chose "Two kernels; a development image may be published once the Mac project's tests show it starts", and wrote:

> "a. Yes for two kernels then. We'll need a non-mac arm64 image for qualcomm/nvidia laptops. b. Ok. Happy to use newer versions for everyone if available. c. Can we have apple silicon runners? Or would that not be enough?"

## Context

Our arm64 image has one kernel, used by virtual machines and by our tests. A Mac needs a kernel that differs in two ways: it carries drivers that mainline Linux does not have yet, and it is built with 16 KiB memory pages, which Apple Silicon's memory-mapping unit for devices, its display controller and its graphics chip require (confirmed by the Mac project's coordinator). The image itself is the same for both page sizes ([D176](D176-one-aarch64-image-4k-disk-formats.md)).

## Options considered

1. **Two kernels.** Ours for virtual machines, tests and other arm64 machines; the Mac's for Macs. Measured with a stand-in variant: about 84 minutes of one runner when the variant's kernel changes, about 23 minutes otherwise, and a small cache entry.
2. **One kernel, the Mac's, for every arm64 machine.** One build fewer. Every arm64 virtual machine and test would then run the Mac project's unfinished drivers and the larger pages, and a fault there would stop all arm64 tests.

## Why this option

The owner's reason: "We'll need a non-mac arm64 image for qualcomm/nvidia laptops." Rouge is meant to run on arm64 laptops that are not Macs, and those are served by a kernel that does not carry Apple's drivers or page size. That is also a statement of what the project targets, and the vision now says so.

## The graphics library

The Mac's graphics chips need a graphics library (Mesa) with drivers that the version in our base may not have. The coordinator's question was whether the Mac image may carry its own copy. The owner: "Happy to use newer versions for everyone if available." So the first choice, when the Mac project says the shared version is not enough, is a newer version for every image, and a copy for the Mac alone only if that is not possible. Nothing is built for this now. Not known: whether the drivers the Mac needs are in any released version, or only in the Mac project's branch. Flatpak apps bring their own graphics library through an extension, so the same question will come back for apps on a Mac.

## Publishing on the hardware project's own tests

Decided: a Mac image for development may be published once the Mac project's tests show that it starts. A release needs more; the coordinator's proposal, a recorded start of that exact image on a Mac, was in the question and was not objected to.

The owner asked: "Can we have apple silicon runners? Or would that not be enough?" The coordinator's answer, from GitHub's documentation: the build service's Apple Silicon runners are macOS virtual machines. They cannot start another operating system on the hardware, and they cannot start a virtual machine inside themselves (nested virtualization is not supported there). So they would not be enough. Two things would be:

- A start of the Mac image in a virtual machine on our existing arm64 Linux runners: the Mac project's kernel also starts in a virtual machine. It shows that the image starts and nothing about Apple's hardware.
- A Mac of our own kept for tests, driven the way the x86_64 lab machine is: each image installed, started, and its result recorded. That is hardware, a way to recover it remotely, and the Mac project's time. It is the only automatic check of what is specific to a Mac.

Which of these is set up, and when, is open (Q173).

## What it costs

- A second arm64 kernel to build, cache and keep working: about an hour of one runner at each change of the Mac's kernel.
- Two arm64 kernels to test: our tests run the generic one; the Mac's is tested by the Mac project, and by a start in a virtual machine if that is set up.
- A development image for Macs may be published with a fault that only shows on hardware we do not have in our builds.

## Links

- The variant pattern: [D177](D177-hardware-variants-in-our-tree.md), [D186](D186-hardware-variants-the-owners-calls.md); [specs/28-hardware-profiles.md](../specs/28-hardware-profiles.md), section 11.
- One image for both page sizes: [D176](D176-one-aarch64-image-4k-disk-formats.md), [specs/36-page-sizes.md](../specs/36-page-sizes.md).
- Nested virtualization on hosted macOS runners: [GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).
- Open: tracker Q173. Board task T243.
