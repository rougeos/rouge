---
id: D1
title: Target both x86_64 and aarch64
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D117]
specs:
  - specs/01-base-system.md
  - specs/07-from-source-base.md
  - specs/03-app-model.md
---

# D1: Target both x86_64 and aarch64

Rouge is built for both 64-bit PC processors (x86_64) and 64-bit ARM processors (aarch64), as equals. Neither is a secondary port.

**Status:** decided on 2026-12-10 by the owner. The first real machines for each architecture were named on 2026-12-11 ([D117](D117-first-hardware.md)).

## Context

The founding brief described the system but did not name a processor architecture. The owner was asked whether to target x86_64 or aarch64 and answered: "Both."

## Options considered

- x86_64 only.
- aarch64 only.
- Both, as first-class targets.

## Why

No reason was recorded.

## Costs and accepted consequences

- Every candidate base was judged on its aarch64 support. This ruled out an Arch Linux base, which has no official aarch64 port, and counted against projects whose aarch64 images are built but never boot-tested ([01-base-system.md](../specs/01-base-system.md), criterion C4; [07-from-source-base.md](../specs/07-from-source-base.md) section 4.1).
- Everything is built and boot-tested twice. With a from-source base ([D18](D018-from-source-base.md)) that includes building and signing our own kernel for both architectures at every point release.
- GitHub's hosted arm64 runners have no hardware virtualization, so aarch64 boot tests in CI run emulated and slowly, or on a local machine.
- Some popular proprietary apps have no aarch64 Flatpak build (Steam, Discord, Spotify, Zoom and others). No app model fixes that ([03-app-model.md](../specs/03-app-model.md) section 3).
- Nvidia support on aarch64 is not covered by existing work and is an open question (Q43).

## Supersedes and superseded by

Nothing. Refined by [D117](D117-first-hardware.md), which names the first real hardware: two Apple Silicon Macs on aarch64, a Framework 13 and probably an Alienware desktop on x86_64.

## Where the detail lives

- [01-base-system.md](../specs/01-base-system.md): criterion C4 and how each base candidate handles aarch64.
- [07-from-source-base.md](../specs/07-from-source-base.md) sections 4.2 and 5: aarch64 in freedesktop-sdk and in public build caches.
- [03-app-model.md](../specs/03-app-model.md) section 3: aarch64 coverage on Flathub.
