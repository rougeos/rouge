---
id: D7
title: Builds run on GitHub; OrbStack for local Linux machines
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/01-base-system.md
  - specs/06-build-pipeline.md
---

# D7: Builds run on GitHub; OrbStack for local Linux machines

Official builds run on GitHub Actions and publish to GitHub's container registry (GHCR). For local work, OrbStack provides Linux containers and Linux machines on the development Mac.

**Status:** decided on 2026-12-10 by the owner. An operational decision.

## Context

The founding brief asks for builds made entirely in the cloud, ending in an OCI image (the standard container image format). Development happens on an Apple Silicon Mac, which cannot build Linux images natively. The owner approved both proposals: GitHub for builds, OrbStack locally.

## Why

No reason was recorded beyond the approval.

## Costs and accepted consequences

- GitHub's hosted runners have limited disk space and no hardware virtualization on arm64, which shapes how builds and boot tests run.
- OrbStack cannot boot our own disk image, which led to [D14](D014-qemu-boot-tests.md).

## Supersedes and superseded by

Nothing. Related: [D14](D014-qemu-boot-tests.md) (boot tests), [D17](D017-local-build-machine.md) (which machine runs local work), [D27](D027-image-on-ghcr.md) (the published image name).

## Where the detail lives

- [01-base-system.md](../specs/01-base-system.md), criterion C3 and section 6.
- [06-build-pipeline.md](../specs/06-build-pipeline.md): the first build slice, run under OrbStack.
