---
id: D449
title: Each kind of computer has an image name of its own
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D189, D194]
specs:
  - specs/21-boot-integrity.md
  - specs/25-hardware-lab.md
---

# D449: Each kind of computer has an image name of its own

Images are published under one name for each kind of computer: `rouge`, `rouge-nvidia` and `rouge-apple` for people, `rouge-dev` and `rouge-apple-dev` for development. What stands behind the colon is the version, or `latest`, and never the kind of computer.

**Status:** decided on 2026-12-27 by the owner, answering task T2074 (the first of two options, as recommended). Not built yet. The Mac's development image is the first to use it, before anything for a Mac has been published.

## Context

The development image is `rouge-dev` ([D189](D189-the-dev-image-is-published-as-rouge-dev.md)), for PCs and for ARM computers in general. A Mac needs an image of its own, with another kernel ([D187](D187-two-arm64-kernels.md)). It had been prepared as `rouge-dev:apple`, with versions such as `apple-1.2026…`, because that took the least to set up. The owner asked why it was not `rouge-apple-dev`.

## Options considered

1. **A name for each kind of computer.**
2. **One name, with a mark behind the colon** for what is not a PC.

## Why

- **It is safer.** A computer checks our signature before it takes an update. The signature covers the name but not what stands behind the colon. With names, a Mac refuses an image made for a PC. With marks, both would pass as one of ours.
- Versions stay simple: `rouge-apple-dev:1.2026…`.
- `rouge-nvidia` was already planned as a name of its own ([D142](D142-base-and-nvidia-images.md)).

It was the cheapest moment to choose: no Mac follows the old name, so nothing has to move.

## What it costs, and what is accepted

- One more page on GitHub for each name, and one more line in the list of names that a computer trusts.
- A new name may start as private there, and somebody has to make it public once.

Download size does not change. Parts that two images share are recognized by their content, whatever the name. Of the 94 parts of `rouge-nvidia`, 84 were the same as in `rouge` when that was measured.

## What it does not change

- Nvidia needs no development image of its own: `rouge-dev` for PCs carries Nvidia's driver already.
- Versions are numbered as [D194](D194-versions-follow-the-reference-apps-scheme.md) says.

## Links

- [21-boot-integrity.md](../specs/21-boot-integrity.md), section 8, and [25-hardware-lab.md](../specs/25-hardware-lab.md).
- Tasks T2074 (the question and the building) and T1877 (the Mac's first publication).
