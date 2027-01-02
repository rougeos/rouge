---
id: D284
title: Every touchpad that gives what our library needs is read by it, external ones too
status: decided
date: 2027-01-01
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D222]
specs:
  - desktop/compositor/docs/proposals/touchpad.md
  - specs/kit-plan.md
---

# D284: Every touchpad that gives what our library needs is read by it, external ones too

From stage 5 on, our own touchpad library reads every touchpad that reports its contacts and their place in millimeters, whether it is built into a laptop or connected by USB or Bluetooth. The stock input library keeps the touchpads that do not report that, and stays the way back for each of the others.

**Status:** decided on 2027-01-01 by the owner, as stage 5 was started (task T3194). It refines [D222](D222-the-touchpad-is-read-by-our-own-library.md), which gave the touchpad to a library of our own in eight stages. Nothing of it is on for anybody until the owner has tried it, on a laptop's touchpad and on an external one.

## Context

The design behind D222 let stage 5 read one class of touchpad, the one it would be tuned and tested on. Every other touchpad, the external ones among them, was to stay with the stock library until stage 8, and each was to be added to a list once its recorded traces had passed.

Stage 5 was started because moving a canvas with two fingers feels locked to one direction. The stock library holds a stroke to one axis until the fingers have moved several millimeters across it, and offers no setting for that.

## Options

1. **One class first, more by a list (the design's).** What is tuned is what is read. An external touchpad keeps the fault that stage 5 is there to end.
2. **Every touchpad with the capabilities (chosen).** The rule is what a device reports, and there is no list.

## Why

The owner: "I don't think we should keep external pads on libinput, it's going to be the same problem."

## What it costs, and what is accepted

- Touchpads that nobody here has tried are read by our library. Its thresholds are therefore in millimeters and seconds and lean on no one size, and its tests use invented touchpads of many sizes, rates and abilities.
- Two touchpads at once, and one that is unplugged in the middle of a stroke, are ordinary cases from the start.
- A wireless touchpad's reports come unevenly. The library has to even out what it makes of them.
- The way back matters more: a fault hands that one touchpad to the stock library by itself, and a person can choose it for each.

## Links

- `desktop/compositor/docs/proposals/touchpad.md`, sections 6.1, 10.2 and 10.3.
- Tasks T3194 (stage 5), T3195 (which reader gets a device), T3196 (the library's core), T3198 (the trial).
