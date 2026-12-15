---
id: D140
title: The OS starts as quickly as possible and leaves no performance on the table
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refines: [D132]
specs:
  - specs/00-vision.md
  - specs/24-performance.md
---

# D140: The OS starts as quickly as possible and leaves no performance on the table

The goal is an OS that starts as quickly as possible and leaves no performance on the table. This states the aim behind the performance direction of [D132](D132-performance-like-cachyos.md); it does not yet choose any technique.

**Status:** decided on 2026-12-15 by the owner, as a goal. The targets, how they are measured and which techniques follow from it are open (Q119).

## Context

[D132](D132-performance-like-cachyos.md) set CachyOS as the model for performance tuning. The study that followed ([24-performance.md](../specs/24-performance.md)) recommended spending effort on the kernel and the scheduler, and keeping the rest of the base at freedesktop-sdk's processor baseline, because independent measurements put the gain of a newer baseline at about 1% for most software while it costs the public build cache and, if several levels are shipped, multiplies the images.

The goal was stated while the project was working out how many image variants hardware support would need (Q128): kernels, large additions such as Nvidia's driver, and processor levels are each an axis that multiplies images.

## The decision, in the owner's words

"The goal will be an OS that starts as quickly as possible and leaves no performance on the table."

## Options considered

None were put to the owner; this was given as a goal.

## Why

No reasoning beyond the statement was recorded. It follows the owner's earlier direction that the product should have the reliability and quality of a commercial product ([D139](D139-open-source-product-standard.md)) and the best possible user experience (D132).

## Costs and accepted consequences

Nothing has been accepted yet beyond the goal. What it puts back on the table, as the orchestrator's reading and not the owner's decision:

- **The recommendation to stay at the processor baseline has to be re-examined, not assumed.** "About 1% for most software" is performance left on the table by this goal's wording. Ways to take it without multiplying images exist and have to be costed: one newer baseline for everyone (which sets a minimum machine and means building the whole base ourselves, without the public cache), or newer-level builds of selected hot libraries carried inside the same image and chosen by the loader at run time.
- **Start-up time needs a budget and a measurement.** Firmware, boot loader, kernel, the unlock of the user's folder, and the desktop each take a share; only some are ours. The first hardware run measured about 55 seconds from restart to a network login on the lab desktop, most of it firmware; nothing has been tuned.
- **Earlier limits still hold.** Sleep and power win where they conflict with speed ([D119](D119-sleep-and-power.md)); the integrity guarantee is not traded for start-up time ([D102](D102-os-integrity-guarantee.md)); builds stay reproducible ([D2](D002-product-for-others.md)).

## Supersedes and superseded by

Supersedes nothing. Refines [D132](D132-performance-like-cachyos.md).

## Where the detail lives

- [00-vision.md](../specs/00-vision.md), under the owner's refinements.
- [24-performance.md](../specs/24-performance.md).
- [open-questions.md](../specs/open-questions.md), Q119.
