---
id: D427
title: A laptop stays on with its lid closed while a monitor and the charger are both connected
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D135]
specs:
  - specs/22-sleep-and-power.md
---

# D427: A closed lid, a monitor and the charger

A laptop goes on working with its lid closed while a monitor and the charger are both connected. When either one goes, it sleeps within 5 seconds. In every other case a closed lid means sleep, as before.

**Status:** decided on 2026-12-26 by the owner, answering task T1569 with the first of three options, as recommended.

## Context

[D135](D135-sleep-choices.md) says that a closed lid always sleeps. Monitors were not part of that question. The desktop is learning to draw on several screens, and under that rule a laptop on a desk would have to stay open to use its monitor.

## The options

1. It stays on while both the monitor and the charger are connected, as on a Mac. Chosen.
2. It stays on while a monitor is connected, on battery too.
3. A closed lid always sleeps, as decided before.

## Why

The owner took the recommended option and gave no further reason. The reason given with it: a laptop used at a desk works as people expect, and since it sleeps as soon as the monitor or the charger goes, it never runs in a bag.

## Costs and consequences accepted

- With the lid closed on battery, a laptop sleeps even though a monitor is connected.
- The service that handles sign-ins cannot tell these cases apart by its settings alone: by default it lets a laptop with a monitor stay on, on battery too. A small part of our own holds the lid's action back while both are connected.
- A setting that lets chosen agents work on with the lid closed stays possible later, as D135 says.

## Links

- [D135](D135-sleep-choices.md)
- [specs/22-sleep-and-power.md](../specs/22-sleep-and-power.md)
- Tasks T1569 and T985
