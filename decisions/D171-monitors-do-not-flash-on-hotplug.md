---
id: D171
title: Connected monitors do not flash when another one is plugged in
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D171: Connected monitors do not flash when another one is plugged in

Multi-monitor support behaves as much as possible like macOS: plugging in a monitor does not make the monitors already connected flash.

**Status:** decided on 2026-12-18 by the owner, as a longer-term goal. Not designed or built ([Q166](../specs/open-questions.md)).

## The decision, in the owner's words

> "For multi-monitor support, it should be as much as possible like macOS, where the connected monitors don't flash when plugging in a new one."

## Why

The owner gave macOS as the reference and no further reason. It fits the reference the desktop follows for behaviour ([D063](D063-the-classic-macos-guidelines-are-the-ux-reference.md)).

## Options considered

None were compared; the owner stated the goal.

## What it costs, and what is not known

The orchestrator's observations, none decided.

- **Where the flash comes from.** A monitor goes black for a moment when its display mode is set again. On Linux desktops this happens on a hotplug when the compositor applies a new configuration to every output at once, or when the driver has to stop a running output to start another.
- **The compositor's part.** With atomic mode setting, a compositor can change only the outputs that change and leave the others running. Ours has to be written that way from the start: a hotplug adds or removes one output, and nothing else is touched unless the hardware requires it.
- **The driver's part, which we do not control everywhere.** Some hardware cannot add an output without disturbing another: outputs that share a clock or a link (monitors chained on one DisplayPort connector, some docks), a link that has to retrain at a lower rate when bandwidth is shared, or a driver that asks for a full mode set to change its configuration. The kernel reports this when asked to test a change. So the goal is "as much as possible", as the owner says: never where it can be avoided, and a written list of where it cannot.
- **To measure, on each driver we support:** the open-source drivers and Nvidia's, with a second screen on the lab desktop (it has one screen today). Not measured yet.
- **The same care applies to other events** the owner did not name and that flash on other systems: changing one monitor's resolution, scale or refresh rate, switching variable refresh on, waking from sleep, and the hand-over from the start-up screen to the desktop.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- Open design: tracker Q166; board task T121.
