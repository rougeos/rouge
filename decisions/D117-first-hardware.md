---
id: D117
title: "First real hardware: two Apple Silicon Macs, a Framework 13 and probably an Alienware desktop"
status: refined
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D130]
specs:
  - specs/21-boot-integrity.md
  - specs/07-from-source-base.md
  - specs/08-base-build.md
---

# D117: First real hardware: two Apple Silicon Macs, a Framework 13 and probably an Alienware desktop

The first real machines Rouge targets are, on aarch64, a MacBook Air M5 and a Mac mini M6, and on x86_64, a Framework 13 laptop and, probably, an Alienware desktop.

**Status:** decided on 2026-12-11 by the owner. The Alienware desktop is probable, not firm, and its model was not named. It closed open question Q8.

## Context

Until now the OS has been built and tested only in virtual machines. Q8 asked whether to stay on virtual machines first or target specific real hardware early, and which. The working assumption until answered was virtual machines first on both architectures. Rouge targets both x86_64 and aarch64 ([D1](D001-both-architectures.md)), with x86_64 first for now ([D104](D104-x86-first-aarch64-on-mac.md)).

## Options considered

No list of options was put to the owner. The owner named the machines.

## Why

The owner: "Real hardware: macbook air m5, mac mini m6 (we have some other agents working on mac compat). Probably an alienware desktop, and a Framework 13 on the x86 side of things."

No reason was given for these machines.

## Costs and accepted consequences

What it implies, without designing it:

- **Apple Silicon Macs have neither UEFI Secure Boot nor a TPM as PCs do.** The chain that delivers the integrity guarantee ([D102](D102-os-integrity-guarantee.md)) is written for PC firmware and a TPM, so it does not apply to the Macs as written. How the guarantee, and the TPM binding of [D120](D120-tpm-bound-user-folders.md), apply there is open question Q114. First reading, from Asahi Linux's documentation, is recorded there; nothing is designed. Work on Mac compatibility is under way elsewhere in the project.
- Until this decision, the boot-integrity spec said Apple Silicon was not a target for its design; that no longer holds.
- **x86_64 first still stands** ([D104](D104-x86-first-aarch64-on-mac.md)). The x86_64 machines are the Framework 13 and the probable Alienware desktop.
- Owning the kernel ([D18](D018-from-source-base.md)) makes kernel and firmware behaviour on each named machine our responsibility ([07-from-source-base.md](../specs/07-from-source-base.md) section 10).
- No real-machine test has been run yet. Enrollment of our Secure Boot key on real PC firmware is not tested ([08-base-build.md](../specs/08-base-build.md)).

## Supersedes and superseded by

Supersedes nothing. It refines [D1](D001-both-architectures.md) by naming the first real machines for each architecture. It leaves [D104](D104-x86-first-aarch64-on-mac.md) unchanged. It closed Q8 and led to Q114.

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md) section 7.5: aarch64 hardware and the boot chain.
- [07-from-source-base.md](../specs/07-from-source-base.md) section 10: hardware scope and kernel ownership.
