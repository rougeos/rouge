---
id: D103
title: What the integrity guarantee covers, and what it cannot
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/21-boot-integrity.md
---

# D103: What the integrity guarantee covers, and what it cannot

The guarantee of [D102](D102-os-integrity-guarantee.md) is a cryptographic one with stated limits, and those limits are accepted.

**Status:** decided on 2026-12-10 by the owner.

## Context

Having asked for a hard guarantee that the OS is exactly what was shipped, the owner was told what such a guarantee can and cannot mean, so that the project would not promise more than can be delivered.

## The scope

Guaranteed, for as long as the project's signing key stays secret:

- **A change made to the disk while the machine is off.** Any altered byte of the bootloader, the kernel or an OS file is detected, and the changed system does not run.
- **A different system started on the machine.** The TPM, the machine's security chip, records what was started and does not release the keys it holds to anything but the unmodified system.

Accepted as outside what a software design can guarantee:

- **Someone with physical access who reconfigures the firmware,** for example by turning Secure Boot off. They can then start a modified system. The keys held by the TPM stay locked, but a fake sign-in screen could still capture a password.
- **A compromise of the system while it is running.** Verification covers what is on the disk, not what is in memory. Restarting returns to a clean system.
- **Theft of the project's signing key.**

To be closed, not accepted:

- **Starting an older, genuine but vulnerable system.** Rollback protection is required (Q104).

## Options considered

1. Promise "cannot be tampered with" without qualification.
2. State exactly which attacks are stopped by cryptography, which depend on hardware or on a key staying secret, and which are not covered. Chosen.

## Why

The owner, shown this scope: "I'm fine with these guarantees." A guarantee that names its limits can be tested and published; an unqualified one cannot.

## Costs and accepted consequences

- The public description of the product must state these limits wherever it states the guarantee.
- One way to narrow the first limit was proposed and is still open: binding each user's folder key to the TPM as well as to the password, so that a modified system cannot open the folder even with the right password. It makes moving a disk to another machine, and recovering from a failed TPM, harder. The owner has not decided this (Q104).

## Supersedes and superseded by

Refines [D102](D102-os-integrity-guarantee.md).

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md): the threat model and, for each attack, what stops it and what risk remains.
