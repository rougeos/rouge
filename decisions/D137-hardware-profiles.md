---
id: D137
title: One image, with a profile per machine, instead of an image per hardware configuration
status: refined
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D142]
specs:
  - specs/27-certification.md
---

# D137: One image, with a profile per machine, instead of an image per hardware configuration

Hardware differences are handled by per-machine profiles inside a common image, chosen by detecting the machine, and not by building a separate image for each hardware configuration.

**Status:** refined on 2026-12-15 by [D142](D142-base-and-nvidia-images.md): Nvidia's driver is delivered as a second image built and released with the base, not as an addition to a common image; profiles remain for small differences. Originally decided on 2026-12-14 by the owner, as a direction. How profiles are built, signed and selected is not designed, and none of it has been tried on our image.

## Context

While allowing small power fixes in our kernel ([D135](D135-sleep-choices.md)), the owner asked how hardware support should be organised: everything in one image with parts switched on by detection, or an image per configuration (a Framework 13 image, an M1 image, an M5 image, an Alienware desktop image), what other distributions do, and whether we could do better.

## Options considered

1. **An image per hardware configuration.** ChromeOS and Android build one per board; Universal Blue and Bazzite publish variants for Nvidia, Framework, Asus, Surface and the Steam Deck.
2. **One image per processor architecture, generic.** Fedora, Ubuntu and Arch: the kernel carries every driver and loads what it detects; quirks for particular models sit in tables in the kernel and the system.
3. **One image per processor architecture, with a profile per machine** (the orchestrator's proposal): each machine's settings (kernel options, power tuning, quirks) as signed data in the image, applied when the machine is detected; large or conflicting parts, such as Nvidia's driver or bulky firmware, as signed additions fetched for the machines that need them; a machine without a profile runs generic.

## Why option 3

The owner: "custom profiles instead of a full different image sounds good."

The orchestrator's reasons for proposing it: every additional image has to be built, signed, tested, published and updated, and reproducibility is measured per image; certification ([D136](D136-certified-for-rouge.md)) stays simple when it means one image on one machine, with the profile as the thing that is tested.

## What it costs and what is not known

- The mechanisms are unstudied. The orchestrator named them from memory (signed extension images, per-hardware parts of the boot image) and has not verified them on our image. A design and a proof are owed before this is built on.
- The existing plan for a separate Nvidia variant of the image ([D13](D013-nvidia-day-one.md)) has to be revisited in this light: under this direction Nvidia's driver would be an addition to the common image.
- Apple Silicon needs its own kernel today, so it would still be its own image. That exception is the orchestrator's statement; the owner did not address it.

## Related

- [D135](D135-sleep-choices.md), [D136](D136-certified-for-rouge.md), [D13](D013-nvidia-day-one.md).
- Closes Q126 as a direction; the design is tracked as Q128.
