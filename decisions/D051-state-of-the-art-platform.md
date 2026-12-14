---
id: D51
title: The platform is state of the art for app developers
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D51: The platform is state of the art for app developers

The platform must be state of the art. It supports control by agents, through easy visibility into apps and their UI; accessibility; and rich animations and transitions. A developer should not feel they are downgrading when building here compared with macOS.

**Status:** decided on 2026-12-14 by the owner.

## Context

Stated by the owner alongside D49 and D50, to set the bar for the framework and the platform it runs on. Earlier decisions already asked for accessibility (D42), performance (D48) and an agent-first desktop (D4). This one sets the comparison point: macOS as a platform to build for.

## Options considered

- **Good enough for our own apps.**
- **On a par with the best existing platform for developers (chosen),** with macOS named as the comparison.

## Why

The owner's stated goal: "We want this to be a state of the art platform", and "People shouldn't feel like they're downgrading when building here vs on macOS." No further reason was given.

## Costs and accepted consequences

- Animation and transitions become a requirement of the framework and the compositor, not a finish applied later. Candidates without an animation system, or that cannot blur or composite layers, are marked down.
- Agent access is part of the platform's contract with apps: every app built with the framework exposes a readable, drivable structure without extra work by its developer.
- Accessibility must be complete, including the parts the proofs found missing in several candidates, such as readable text fields.
- The comparison with macOS is demanding. It covers the framework, the tools around it and the documentation, and it will take sustained work to meet.

## Supersedes and superseded by

Supersedes nothing. Raises the bar set by D4, D42 and D48.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.12
- [specs/open-questions.md](../specs/open-questions.md), Q4
