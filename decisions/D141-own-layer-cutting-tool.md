---
id: D141
title: The image is cut into layers by our own tool, which remembers the previous build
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

# D141: The image is cut into layers by our own tool, which remembers the previous build

The OS image is split into layers by a tool of our own, inspired by chunkah, with further optimisations: above all, it takes the previous image's layout into account, so that files stay in the layer they were in and an update downloads little more than what changed.

**Status:** decided on 2026-12-15 by the owner, as the approach to build. The tool does not exist yet and nothing has been measured; if the measurements contradict the choice, this record is revised.

## Context

bootc, at the version we ship (1.17.6, composefs backend), skips any layer a machine already holds and downloads every other layer whole; it fetches nothing finer than a layer. Our image was exported as one layer, so every update downloaded all of it: 2,508 MiB on the lab's test machine for a one-line change and for a kernel change alike (measured on 2026-12-14).

How the image is cut therefore decides the size of every update. One floor remains whatever the cut: the signed kernel image carries the fingerprint of the whole system, so it changes with every build (about 66 MB today).

## Options considered

The comparison is in [29-image-layers.md](../specs/29-image-layers.md), which arrives on `main` with the work itself.

- **A few layers by folder,** cut by our own script. Simple; a freedesktop-sdk update still downloads most of the image.
- **Layers by build element,** cut by our own script. Stable by construction; coarser than a content-based tool.
- **chunkah,** the content-based tool that Universal Blue now uses by default, with a plugin recording which build element owns each file, as their BuildStream image (Dakota) does. Finest layers and proven in use. It has no memory of the previous build: it assigns files to layers from statistics over the whole image, so a change in one place can move unrelated files to other layers. Feeding it ownership from BuildStream needs an extra step that writes extended attributes on a copy of the tree.
- **Stacked layers from BuildStream compositions.** Few, thick layers.
- **Binary deltas between two versions** (bootc supports applying them). Possible later, on top of any cut; needs release tooling and is not signed upstream yet.
- Rejected early: zstd:chunked (bootc's composefs backend downloads whole layers anyway), and Universal Blue's older tools, which need a package database we do not have.

The owner first leaned towards chunkah, and set aside one requirement the orchestrator had added: that an Nvidia image share every layer but one with the base image. In the owner's words: "It's not that important to guarantee that the nvidia image is base image + 1. That's more of a build optimization so that we don't have to run two full parallel builds."

## The decision, in the owner's words

"We can make a new tool inspired by chunkah but with further optimizations, like taking into account the previous image."

## Why

The owner's stated reason is the further optimisations a tool of our own allows, with memory of the previous image as the example. That memory is exactly what the comparison found missing in chunkah. No other reasoning was recorded.

## Costs and accepted consequences

Nothing was weighed explicitly. What follows from the choice, as the orchestrator's reading:

- **A tool to write and maintain,** where an existing one is in production use elsewhere.
- **The previous layout becomes a build input.** Builds are reproducible bit for bit ([D2](D002-product-for-others.md)), so the layout must be pinned like any other source (a file in the repository), not read from a registry at build time. Who updates it, and when, is part of the design.
- **The integrity guarantee is untouched by the cut,** and that has to be shown, not assumed: the merged tree and its fingerprint must not depend on how it is split ([D102](D102-os-integrity-guarantee.md)).
- **The choice rests on estimates until measured.** The test that matters is a series of real consecutive builds: how much a machine downloads at each step, against what the changed files alone would need.

## Supersedes and superseded by

Supersedes nothing.

## Where the detail lives

- [29-image-layers.md](../specs/29-image-layers.md): the comparison, the design and the measurements.
- [08-base-build.md](../specs/08-base-build.md): how the image is built, sealed and exported.
- [open-questions.md](../specs/open-questions.md), Q107.

## Sources

- [chunkah](https://github.com/coreos/chunkah).
- [Dakota](https://github.com/projectbluefin/dakota), Universal Blue's BuildStream image.
