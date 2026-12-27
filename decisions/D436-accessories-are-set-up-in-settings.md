---
id: D436
title: Accessories can be customized in Settings, first those that lack good support on Linux
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D436: Accessories in Settings

Rouge has great support for customizing hardware. When a known accessory is connected, its most common features appear in Settings, with nothing to install. AirPods are supported natively, as part of the Apple compatibility suite.

**Status:** decided on 2026-12-27 by the owner, as a goal of the vision. Not designed, not scheduled. The research is task T1911.

## The decision, in the owner's words

> Part of the vision: great hardware customization support. Think LogiOptions already integrated in settings for the most common features when Logitech hardware is detected. For some more advanced use cases, we might ship an app as 3rd party download in the store. But the idea is to focus on hardware that doesn't have good app support on Linux.
>
> Airpods will of course be part of that, shipped natively as part of our apple compatibility suite.

## Options and reasons

The owner stated a goal. The reason given is the focus: hardware that has no good app on Linux today. No options were compared.

## What is open

- Which accessories and which features come first (T1911).
- What "more advanced" means, and whether that app is ours. The coordinator reads the owner's words as an app that is downloaded from the store and does not come with the system; "might" leaves it open.
- What such an app may reach. A sandboxed app gets no direct access to a device today, so it needs a narrow way to one kind of accessory, and that is the owner's to rule on ([D184](D184-app-permissions-start-from-block-everything.md)).
- Whether an accessory's own memory is written, or the settings are applied by the computer and differ for each person.

## What already leans this way

The coordinator's observations: the system already recognizes hardware and loads what belongs to it ([28-hardware-profiles.md](../specs/28-hardware-profiles.md)), and only programs of the system run outside a sandbox ([D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)). So the part that speaks to an accessory is a service of ours, and Settings shows what that service offers.

## Links

- [00-vision.md](../specs/00-vision.md)
