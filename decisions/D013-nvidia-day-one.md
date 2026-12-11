---
id: D13
title: Nvidia is supported on day one
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/01-base-system.md
  - specs/07-from-source-base.md
  - specs/03-app-model.md
---

# D13: Nvidia is supported on day one

Machines with Nvidia graphics are supported from the first release, with a one-time signing-key enrollment at install.

**Status:** decided on 2026-12-10 by the owner. It still holds after the change of base ([D18](D018-from-source-base.md)), but the enrollment it describes now applies to every user, not only Nvidia users.

## Context

Nvidia's kernel drivers are not part of the Linux kernel. They must be built for the exact kernel in the image and signed with a key that kernel trusts, or Secure Boot refuses to load them. The base analysis asked the owner whether Nvidia was needed on day one and whether its cost, a key enrollment prompt at install, was acceptable ([01-base-system.md](../specs/01-base-system.md) section 7, question 3). The owner answered: "Yes nvidia on day one."

Terms: a **Machine Owner Key** (MOK) is a key the user enrolls once, through a prompt at boot, so that the system trusts software signed with it.

## Options considered

- Support Nvidia from the first release.
- Leave Nvidia for later, which would have allowed a simpler, fully verified boot with our own keys from the start.

## Why

No reason was recorded.

## Costs and accepted consequences

- **On the Fedora base** ([D9](D009-fedora-bootc-base.md), since superseded), only Nvidia users would have enrolled a key, following Universal Blue's pattern of signed kernel modules built in CI.
- **On the from-source base**, every user enrolls our key anyway, because we sign our own kernel. Nvidia's open kernel modules are built from each driver release against our kernel and signed with the same key, following Bluefin's Dakota. They support Turing and newer GPUs only ([07-from-source-base.md](../specs/07-from-source-base.md) section 4.1).
- Every kernel update means rebuilding and re-signing the Nvidia modules, and driver updates bring their own regressions.
- Signed modules are an exception to bit-for-bit reproducibility ([D10](D010-reproducibility-definition.md)).
- Existing from-source Nvidia work covers x86_64 only; whether aarch64 needs it is open (Q43).
- Flatpak apps need Nvidia user-space libraries that match the kernel driver exactly; where those come from is open (Q57).

## Supersedes and superseded by

Nothing. It closed open question Q32.

## Where the detail lives

- [01-base-system.md](../specs/01-base-system.md) section 3.3 (Nvidia on Fedora) and section 5 (risks).
- [07-from-source-base.md](../specs/07-from-source-base.md) sections 4.1 and 4.6 (Nvidia on the from-source base).
- [03-app-model.md](../specs/03-app-model.md) section 7 (Nvidia and Flatpak apps).
