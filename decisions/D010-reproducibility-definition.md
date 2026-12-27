---
id: D10
title: "\"Reproducible\" means pinned inputs now, bit-for-bit as a measured goal"
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/01-base-system.md
  - specs/06-build-pipeline.md
  - specs/07-from-source-base.md
---

# D10: "Reproducible" means pinned inputs now, bit-for-bit as a measured goal

Every build input is pinned and the build runs without network access from the start. Producing bit-for-bit identical images is a goal, measured on every build from the first one, but not yet a requirement that blocks a release.

**Status:** decided on 2026-12-10 by the owner. It survived the change of base ([D18](D018-from-source-base.md)) unchanged.

## Context

The founding brief asks for "100% reproducible builds". The base analysis showed that the phrase has two quite different meanings, and that the choice between them decides which bases are viable ([01-base-system.md](../specs/01-base-system.md) section 4.1):

- **Pinned and hermetic (D-PIN):** every input is identified by a content hash and fetched from a source that will keep serving it, and the build cannot reach the network. Rebuilding gives the same files with the same contents, but not necessarily the same bytes in the image.
- **Bit-for-bit (D-BIT):** anyone rebuilding the same commit gets an identical image digest, so they can check our published image without trusting our build machines. This has two levels: identical assembly from the same binary packages, or identical packages rebuilt from source as well.

## Options considered

The analysis put the question to the owner as three options:

- (a) pinned and hermetic only;
- (b) bit-for-bit at image level, from pinned binary packages;
- (c) bit-for-bit from source, all the way down.

It noted that (a), with bit-for-bit as a goal, kept Fedora viable; (b) pointed to mkosi on Debian; (c) to Nix or a full-source bootstrap such as StageX.

## Why

The owner chose pinned inputs with bit-for-bit as a goal in the same answer that chose the Fedora base: "Yes for Fedora as base, with bit for bit as goal." No separate reason was recorded for the definition itself.

When the base later moved to a from-source build, the evaluation had listed "bit-for-bit from source is a v1 requirement" as one condition for switching. The owner switched without making it a requirement, so this definition still stands.

## Costs and accepted consequences

- Every input is pinned: base images, tool images, packages or sources, build tools, CI actions.
- Every build is compared against a second build and the differences are reported. On the Fedora slice the measurement found every file identical and one metadata string different ([06-build-pipeline.md](../specs/06-build-pipeline.md) section 4).
- On the from-source base, pinning comes by construction: BuildStream pins every source and builds without network. freedesktop-sdk runs a weekly bit-for-bit rebuild check on both architectures, but nobody has published image-level bit-for-bit results for a bootable image built this way ([07-from-source-base.md](../specs/07-from-source-base.md) section 4.4).
- Nvidia's signed kernel modules cannot be bit-for-bit reproducible, because the signature is not. That is a known exception.

## Supersedes and superseded by

Nothing. It closed open question Q1.

## Where the detail lives

- [01-base-system.md](../specs/01-base-system.md) section 4: the two definitions and how each base fares.
- [06-build-pipeline.md](../specs/06-build-pipeline.md) section 4: the measured gap on the Fedora slice.
- [07-from-source-base.md](../specs/07-from-source-base.md) section 4.4: reproducibility on the from-source base.
