---
id: D136
title: There will be a "certified for Rouge" programme for hardware
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/27-certification.md
  - specs/22-sleep-and-power.md
---

# D136: There will be a "certified for Rouge" programme for hardware

Rouge will mark specific hardware configurations as "certified for Rouge", on the basis of a defined set of criteria and a testing protocol. Neither exists yet; a document now collects what they should contain.

**Status:** decided on 2026-12-14 by the owner, as a direction. The criteria, the protocol, the tiers and who runs the tests are not decided.

## Context

The sleep and power plan proposed publishing a list of machines on which sleep is certified, in three tiers ([22-sleep-and-power.md](../specs/22-sleep-and-power.md) section 7). When accepting the sleep targets ([D135](D135-sleep-choices.md)), the owner widened that to the hardware as a whole.

## The decision, in the owner's words

"We will need to define a clear set of criteria for a certification process so that we can mark some hardware configurations as 'certified for Rouge'. Please start a doc to track this so that we can define a testing protocol down the road."

## Options considered

None were put to the owner; this was given as a direction. The record does not supply alternatives that were not discussed.

## Why

The owner gave no reason beyond the statement above. The orchestrator's reading, not the owner's words: the product's promises (sleep that works, an OS that is exactly what was shipped) depend on the machine, so they can only be made for machines that were tested.

## What it costs

Not known until the protocol exists: test equipment, time per machine and per OS release, and the upkeep of a published list.

## Related

- [27-certification.md](../specs/27-certification.md): the tracking document.
- [D119](D119-sleep-and-power.md), [D135](D135-sleep-choices.md), [D117](D117-first-hardware.md).
- [D137](D137-hardware-profiles.md) (a profile per machine) and Q127 (the criteria and protocol) in [open-questions.md](../specs/open-questions.md).
