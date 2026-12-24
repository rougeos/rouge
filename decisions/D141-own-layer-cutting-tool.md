---
id: D141
title: The image is cut into layers by our own tool, inspired by chunkah
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/29-image-layers.md
  - specs/08-base-build.md
---

# D141: The image is cut into layers by our own tool, inspired by chunkah

The OS image is split into layers by a tool of our own, inspired by chunkah, so that an update downloads little more than what changed. Its first version uses heuristics like chunkah's and no memory of the previous image; taking the previous image into account is a later improvement.

**Status:** decided on 2026-12-15 by the owner, as the approach to build, and refined by the owner the same day (see "Refinement" below). The tool, `layerkeep`, was built and measured the same day and is on `main` (see "What the measurements showed" below).

## Context

bootc, at the version we ship (1.17.6, composefs backend), skips any layer a machine already holds and downloads every other layer whole; it fetches nothing finer than a layer. Our image was exported as one layer, so every update downloaded all of it: 2,508 MiB on the lab's test machine for a one-line change and for a kernel change alike (measured on 2026-12-14).

How the image is cut therefore decides the size of every update. One floor remains whatever the cut: the signed kernel image carries the fingerprint of the whole system, so it changes with every build (about 66 MB today).

## Options considered

The comparison is in [29-image-layers.md](../specs/29-image-layers.md).

- **A few layers by folder,** cut by our own script. Simple; a freedesktop-sdk update still downloads most of the image.
- **Layers by build element,** cut by our own script. Stable by construction; coarser than a content-based tool.
- **chunkah,** the content-based tool that Universal Blue now uses by default, with a plugin recording which build element owns each file, as their BuildStream image (Dakota) does. Finest layers and proven in use. It has no memory of the previous build: it assigns files to layers from statistics over the whole image, so a change in one place can move unrelated files to other layers. Feeding it ownership from BuildStream needs an extra step that writes extended attributes on a copy of the tree.
- **Stacked layers from BuildStream compositions.** Few, thick layers.
- **Binary deltas between two versions** (bootc supports applying them). Possible later, on top of any cut; needs release tooling and is not signed upstream yet.
- Rejected early: zstd:chunked (bootc's composefs backend downloads whole layers anyway), and Universal Blue's older tools, which need a package database we do not have.

The owner first leaned towards chunkah, and set aside one requirement the orchestrator had added: that an Nvidia image share every layer but one with the base image. In the owner's words: "It's not that important to guarantee that the nvidia image is base image + 1. That's more of a build optimization so that we don't have to run two full parallel builds."

## The decision, in the owner's words

"We can make a new tool inspired by chunkah but with further optimizations, like taking into account the previous image."

## Refinement, the same day

The decision as first given included memory of the previous image. The orchestrator then pointed out what that means for reproducible builds: the previous layout would have to be a pinned file in the repository, updated by a deliberate step, because a build may not read it from a registry. The owner's answer:

"Ok, if that makes reproducible builds harder, let's not do that for now, and instead do heuristics like chunkah. We can improve later."

So the first version is stateless: its output depends only on the image's contents, on which build element owns each file, and on fixed parameters. The orchestrator's direction for it, not the owner's: prefer rules that look at one component at a time (its name, its size, its kind) over statistics across the whole image, so that a change to one component cannot move another. That gives much of the stability that memory would have given, with nothing extra to pin.

## Why

The owner's stated reason is the further optimisations a tool of our own allows, with memory of the previous image as the example. That memory is exactly what the comparison found missing in chunkah. No other reasoning was recorded.

## Costs and accepted consequences

Nothing was weighed explicitly. What follows from the choice, as the orchestrator's reading:

- **A tool to write and maintain,** where an existing one is in production use elsewhere.
- **Memory of the previous build is deferred.** If it is added later, the previous layout becomes a build input. Builds are reproducible bit for bit ([D2](D002-product-for-others.md)), so the layout must be pinned like any other source (a file in the repository), not read from a registry at build time. Who updates it, and when, is part of the design.
- **The integrity guarantee is untouched by the cut,** and that has to be shown, not assumed: the merged tree and its fingerprint must not depend on how it is split ([D102](D102-os-integrity-guarantee.md)).
- **The choice rests on estimates until measured.** The test that matters is a series of real consecutive builds: how much a machine downloads at each step, against what the changed files alone would need.

## What the measurements showed

Measured on 2026-12-15, in the emulator and over real consecutive states of the repository ([29-image-layers.md](../specs/29-image-layers.md) section 13). The orchestrator read the figures in the results files.

| What changed | One layer | `layerkeep` | Stock chunkah | The changed files alone |
| --- | --- | --- | --- | --- |
| One of our own components | 2,124 MiB | 0.4 MiB | 7.6 to 11 MiB | under 0.4 MiB |
| A kernel option | 2,124 MiB | 82 MiB | 82 MiB | 20 MiB |
| A freedesktop-sdk patch release | 2,124 MiB | 355 MiB | 238 MiB | 115 MiB |

- A sealed image adds the signed kernel image to every update: 62.5 MiB. A one-file change to one of our components downloaded 62.5 MiB in all, against 2,394 MiB before.
- The image is 92 layers, 93 once sealed. Cutting it leaves the system's fingerprint unchanged, two builds give identical layers, and the integrity tests pass on the layered image.
- **Where it is worse than chunkah:** a freedesktop-sdk patch release. It rebuilds components spread across many of the shared layers, and each touched layer is downloaded whole. Changing the fixed parameters within a 100-layer budget did not help. What would: layers that follow how freedesktop-sdk rebuilds (a measured statistic or a hand-kept list), or binary deltas. Neither is built.
- Not measured: anything on hardware, and aarch64.

The choice holds for the changes we make most often, our own components, where it beats both alternatives; it is behind on the rarer freedesktop-sdk bump, which is the first thing to improve.

## Supersedes and superseded by

Supersedes nothing.

## Where the detail lives

- [29-image-layers.md](../specs/29-image-layers.md): the comparison, the design and the measurements.
- [08-base-build.md](../specs/08-base-build.md): how the image is built, sealed and exported.
- [open-questions.md](../specs/open-questions.md), Q107.

## Sources

- [chunkah](https://github.com/coreos/chunkah).
- [Dakota](https://github.com/projectbluefin/dakota), Universal Blue's BuildStream image.
