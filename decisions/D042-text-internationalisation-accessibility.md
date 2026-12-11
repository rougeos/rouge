---
id: D42
title: Full text, internationalisation and accessibility support is required
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D42: Full text, internationalisation and accessibility support is required

The UI framework must properly support all text and internationalisation, and accessibility. A framework that cannot is not chosen, whatever else it offers.

**Status:** decided on 2026-12-10 by the owner.

## Context

Candidate frameworks differ widely here. Some cannot shape complex scripts, some have no accessibility tree, and some expose a tree that screen readers cannot fully read. The project is also agent-first: agents read and drive the UI through the same accessibility tree that screen readers use, so a weak tree hurts both people and agents.

## Options considered

- **Treat text and accessibility as things to improve later.** Choose on programming model and performance first.
- **Make them selection requirements (chosen).** Every candidate is tested on right-to-left and mixed-direction text, complex scripts, emoji, input methods, and what a screen reader can read and do.

## Why

The owner stated this as a requirement when setting the criteria for the framework, without giving a further reason. Two supporting facts are on record elsewhere: the OS is a product for others to install (D2), and the agent interface is built on the accessibility tree (D4).

## Costs and accepted consequences

- Each candidate has gaps that become our work or upstream work. The proofs found, for example, wrong caret placement in right-to-left text and unreadable text fields in one framework, and a Korean rendering bug in another.
- An input-method framework and a screen reader are not in the base system's SDK, so we build and maintain those components ourselves.
- Accessibility must also work at the sign-in screen, before any user has signed in.
- Whether the first version ships tested screen-reader support is still open (Q27).

## Supersedes and superseded by

Supersedes nothing. It turns criteria the first analysis already used into requirements.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), sections 4, 10, 11 and 12
