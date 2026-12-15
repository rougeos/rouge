---
id: D132
title: Performance tuning takes inspiration from CachyOS
status: decided
date: 2026-12-12
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D140]
specs:
  - specs/00-vision.md
---

# D132: Performance tuning takes inspiration from CachyOS

The OS is tuned for performance in the way CachyOS is: compiler flags and scheduler tuning chosen to give the best possible user experience. CachyOS is the model to learn from, not a base to build on.

**Status:** decided on 2026-12-12 by the owner, as a design choice. What it means in practice is not worked out yet; the questions it opens are listed below and tracked as Q119.

## Context

CachyOS is an Arch-based distribution built around performance. From its own site and wiki, and from press coverage (read on 2026-12-12 as search summaries, not studied in depth):

- It publishes its packages several times over, compiled for newer processor levels: x86-64-v3 and x86-64-v4, and a build for AMD Zen 4 and newer. Its installer picks the level the processor supports. Its wiki claims 5% to 20% over the baseline for x86-64-v3; the main independent benchmark found is a 2024 comparison by Phoronix.
- It applies link-time optimization, profile-guided optimization and BOLT to selected packages, and has been extending profile-guided builds.
- Its kernel is built with Clang and ThinLTO and comes in variants by scheduler: the kernel's standard scheduler (EEVDF) with tuning, the BORE patch, and schedulers loaded at run time through sched-ext. Its own pages disagree on which is the default.
- It ships tuned system settings alongside. Their content was not read.

Our base is built from source on freedesktop-sdk ([D18](D018-from-source-base.md)), with our own kernel element, and apps come as Flatpaks ([D21](D021-flatpak.md)).

## The decision, in the owner's words

"Add to design choices: take inspiration from CachyOS for performance optimization (compilation flags, scheduler tuning) to provide the best possible user experience."

## Options considered

None were put to the owner; this was given as a direction. The record does not supply alternatives that were not discussed.

## Why

The owner's stated purpose is the best possible user experience. No further reasoning was recorded.

## Costs and accepted consequences

Nothing has been accepted yet beyond the direction itself. These are the points where it meets earlier decisions, each to be worked out (Q119):

- **Compiler flags against the public build cache.** We do not change freedesktop-sdk's elements, because any change loses its public cache and forces a build from source of everything above. Compiling the whole base for a newer processor level would do exactly that, for every element. The cheap places to apply flags are the elements that are already ours: the kernel, the desktop, and whatever we choose to build ourselves.
- **Apps are not ours to compile.** Flatpak apps and their runtimes come prebuilt from Flathub. Our flags do not reach them; kernel and scheduler tuning does.
- **A newer processor level sets a minimum machine.** x86-64-v3 excludes processors from before about 2013 to 2015. Shipping several levels, as CachyOS does, multiplies builds and images. aarch64 needs its own answer.
- **Reproducibility.** Profile-guided builds depend on a recorded profile. To stay bit-for-bit reproducible ([D2](D002-product-for-others.md)), the profile must be a pinned input like any other source.
- **Scheduler patches.** A scheduler that is not in the mainline kernel is a patch we carry on every kernel update. Run-time schedulers through sched-ext avoid the patch, but must be shown to work under our kernel lockdown ([D102](D102-os-integrity-guarantee.md)).
- **Sleep and power come first.** [D119](D119-sleep-and-power.md) is the one thing not compromised. Where a setting trades battery or sleep for speed, D119 decides.
- **Licenses.** CachyOS's kernel patches are kernel code under the kernel's own license. Its settings packages must be checked before anything is taken from them ([D122](D122-mit-license.md) keeps GPL projects as reference only for our own code).

## Supersedes and superseded by

Supersedes nothing.

## Where the detail lives

- [00-vision.md](../specs/00-vision.md), under the owner's refinements.
- [open-questions.md](../specs/open-questions.md), Q119.

## Sources

- [CachyOS](https://www.cachyos.org), [its kernel repository](https://www.github.com/CachyOS/linux-cachyos), [its wiki on optimized repositories](https://wiki.cachyos.org/bg/features/optimized_repos/) and [on its kernel](https://wiki.cachyos.org/es/features/kernel/).
- Phoronix: [benchmarks of the x86-64-v3 and x86-64-v4 repositories](https://www.phoronix.com/review/cachyos-x86-64-v3-v4/1), [on profile-guided optimization](https://phoronix.com/news/CachyOS-More-PGO-EOY2026).
