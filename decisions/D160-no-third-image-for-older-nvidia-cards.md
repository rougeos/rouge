---
id: D160
title: No third image for older Nvidia cards, for now
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/28-hardware-profiles.md
---

# D160: No third image for older Nvidia cards, for now

There is no third PC image built on Nvidia's older, closed driver for GTX 900 and 1000 series cards. Those cards run on the open-source driver. The question is taken up again if users ask.

**Status:** decided on 2026-12-17 by the owner, who chose "Not for now; revisit if users ask" on the task board (T056). It refines [D142](D142-base-and-nvidia-images.md).

## Context

D142 gives PCs two images: a base image and an Nvidia image. The Nvidia image uses Nvidia's current driver with its open kernel modules, which supports cards from the GTX 16 and RTX 20 series onward. Cards before that (GTX 900 and 1000 series) are supported only by Nvidia's older driver line (the 580 series), whose kernel modules are closed. Supporting them would mean a third image, built, sealed, tested and published with every release ([spec 28](../specs/28-hardware-profiles.md) section 4).

## Options considered

1. **No third image for now**; revisit if users ask. The coordinator's recommendation.
2. **Plan a third image** together with the Nvidia product image.

## Decision and reasons

Option 1. The owner gave no reason beyond the choice. The coordinator's reasons for recommending it, which the owner had in front of them: every image is built, tested and published with every release, so a third one is a standing cost; and D142 itself was accepted on the condition that Nvidia was the only case needing a second image.

## Costs and consequences accepted

- GTX 900 and 1000 series cards run on the open-source `nouveau` driver: less performance and weaker power management than Nvidia's own driver would give. On the one card measured with it in the lab (an RTX 5080, a different generation), it worked for display and sleep, with two unexplained sleep hangs in 90 ([spec 22](../specs/22-sleep-and-power.md) section 12). Nothing was measured on a GTX 900 or 1000 card.
- If users ask, the question comes back with what was learned from building the second image.

## Links

- Refines [D142](D142-base-and-nvidia-images.md).
- Detail: [spec 28](../specs/28-hardware-profiles.md) section 4. The question as asked: task T056; tracker Q135.
