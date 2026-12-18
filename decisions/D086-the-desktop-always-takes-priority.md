---
id: D86
title: The desktop always takes priority; no single app can crash it or take it over
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/15-desktop-guarantees.md
---

# D86: The desktop always takes priority; no single app can crash it or take it over

The desktop is predictable: no single app can crash it, stall it or take it over, and when an app and the desktop compete, for input, for the screen or for the machine's resources, the desktop wins.

**Status:** decided on 2026-12-17 by the owner, as a guiding principle of the desktop's user experience. How each part of it is held is to be designed (Q201).

## Context

The owner gave this as one of the guiding principles of the desktop, with D84 (the way back to the desktop always works) and D85 (no app runs in the background unseen). D84 is one case of it; this is the general rule.

## Options considered

No alternatives were weighed: it was given as a principle. What is open is how it is held, case by case.

## Why this option

The owner, 2026-12-17: "It's all about predictability. A single app should never be able to crash or take over the DE. The DE itself always takes priority."

## Costs and consequences accepted

These are the coordinator's reading of what the principle asks for, to be designed and checked (task T109), not decisions of their own:

- No app code runs in the compositor's or the shell's process. What an app contributes to the desktop (its menus in the menu bar, D80; a status icon) arrives as data.
- The desktop never waits on an app: not to draw a frame, not to answer input, not to close a window.
- The compositor and the shell come before apps for processor time, memory and graphics time, and are the last thing stopped when memory runs out.
- An app that misbehaves (spins, leaks, floods the compositor with requests, holds a grab, stops answering) costs itself, not the desktop.

## Open

Q201: the list of ways an app could crash, stall or take over the desktop, and what holds against each.

## Links

- [specs/15-desktop-guarantees.md](../specs/15-desktop-guarantees.md): the desktop's guarantees to the user.
- [D84](D084-the-way-back-to-the-desktop-always-works.md): the way back to the desktop always works.
- Task T109.
