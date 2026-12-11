---
id: D14
title: Boot tests on the Mac use QEMU with swtpm
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/06-build-pipeline.md
---

# D14: Boot tests on the Mac use QEMU with swtpm

Local boot tests of our disk image run in plain QEMU, with swtpm providing a software TPM, installed on the development Mac with Homebrew.

**Status:** decided on 2026-12-10 by the owner. An operational decision.

## Context

OrbStack ([D7](D007-github-builds-orbstack.md)) runs Linux containers and machines on the Mac, but its machines boot OrbStack's own kernel; it cannot boot a custom disk image. Our image must be booted to test it. QEMU is a general-purpose machine emulator that can boot any disk image, using the Mac's hardware virtualization for aarch64. swtpm emulates a TPM, the security chip that the state model relies on. Installing software on the Mac itself needs the owner's approval, which this decision gave.

## Why

OrbStack cannot boot a custom disk image, so a different tool was needed. The owner approved QEMU once that was known.

## Costs and accepted consequences

Two tools installed on the development Mac, outside the project folder.

## Supersedes and superseded by

Nothing. It closed open question Q30.

## Where the detail lives

- [06-build-pipeline.md](../specs/06-build-pipeline.md) section 8: the boot test steps.
