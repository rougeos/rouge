---
id: D107
title: Debug builds are signed with a separate key that product machines never trust
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/21-boot-integrity.md
---

# D107: Debug builds are signed with a separate key that product machines never trust

Debug builds of the OS are signed with their own key. That key is never enrolled on product machines, so with Secure Boot on, a product machine refuses to start a debug build.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. It answers one of the choices grouped under Q104 and bears on Q10 (how the OS is debugged during development), which stays open for the rest.

## Context

Developers need a build of the OS that can be inspected: one with a shell, persistent logs and fewer restrictions. Such a build must never run on a user's machine in place of the product, or the guarantee of [D102](D102-os-integrity-guarantee.md) would mean nothing. A Secure Boot key is enrolled in the machine's firmware, which then starts only boot programs signed by an enrolled key ([D106](D106-secure-boot-encouraged.md) describes Secure Boot).

The question put to the owner was: "Debug builds signed with a separate key that product machines never trust. Recommended: yes."

## Options considered

The spec set out one proposal ([21-boot-integrity.md](../specs/21-boot-integrity.md) sections 2.11 and 12, question 10). The alternative it was weighed against is signing debug builds with the product key, which would let a debug build, shell included, start on every product machine.

## Why

The owner: "Sure." No reason was recorded beyond accepting the recommendation.

The orchestrator's reasons, from the spec:

- A product machine never boots a debug image. Tamper test T6 checks exactly that: a kernel file signed with the test or debug key is refused.
- A developer who wants a debug build on real hardware enrolls the debug key. That changes the firmware's key list, which the TPM records, so data bound to the TPM stops opening. This is the bargain ChromeOS developer mode makes, where switching modes wipes user data.

## Costs and accepted consequences

- One more key to manage. The spec judges a CI secret acceptable for test and debug keys, since they are never enrolled on product machines ([21-boot-integrity.md](../specs/21-boot-integrity.md) section 6.1). The product key starts as a GitHub secret, with two keys trusted for rotation ([D121](D121-signing-keys.md)).
- Testing a debug build on real hardware means enrolling the debug key on that machine and losing access to its TPM-bound data.
- The protection depends on Secure Boot being on. Secure Boot is not mandatory ([D106](D106-secure-boot-encouraged.md)), and on a machine with it off, any boot program starts, a debug build included.

## Supersedes and superseded by

Supersedes nothing. It refines [D102](D102-os-integrity-guarantee.md) by settling what a debug build may be.

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md) section 2.11 (recovery and debug paths), section 6.1 (the keys) and section 9.1 (tamper test T6).
