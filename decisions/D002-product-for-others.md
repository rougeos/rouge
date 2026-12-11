---
id: D2
title: A product for others to install, probably open source
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D122]
specs:
  - specs/00-vision.md
  - specs/01-base-system.md
---

# D2: A product for others to install, probably open source

Rouge is an operating system for other people to install on their own machines, not a personal setup. It will probably be released as open source.

**Status:** decided on 2026-12-10 by the owner. The license was open (Q12) until 2026-12-11, when the owner chose MIT, for now ([D122](D122-mit-license.md)).

## Context

The founding brief set out what the system should be but not who it was for. Asked, the owner answered: "Product others install, probably open source."

## Options considered

- A personal system for one person's machines.
- A product that strangers install on their own hardware.

## Why

No reason was recorded.

## Costs and accepted consequences

A system that strangers install must work on hardware we have never seen. That turned several things into requirements ([01-base-system.md](../specs/01-base-system.md), criteria C5 and C10):

- Booting with Secure Boot on stock PCs, which trust only Microsoft's signing key unless the user enrolls another.
- An installer.
- Drivers and firmware for real hardware, including Nvidia ([D13](D013-nvidia-day-one.md)).
- Shipping under our own name, with whatever trademark rules our upstreams impose.

"Probably open source" leaves the license open (Q12). It matters for code reuse: a GPL-3.0 license would allow copying code from GPL compositors, while a permissive license keeps the option of using MIT-licensed code under the same terms and may reach a wider audience. Until it is decided, GPL projects are used as reference only.

## Supersedes and superseded by

Nothing. Refined by [D122](D122-mit-license.md): the license is MIT, for now.

## Where the detail lives

- [00-vision.md](../specs/00-vision.md): the owner's refinements.
- [01-base-system.md](../specs/01-base-system.md) section 2: the evaluation criteria this decision introduced.
