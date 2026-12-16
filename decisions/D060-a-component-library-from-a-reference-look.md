---
id: D60
title: A rich component library, starting from the look of a reference app
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D60: A rich component library, starting from the look of a reference app

The framework ships a rich library of components in our own style. Its look starts from the core components of an existing desktop app that the owner pointed to as the reference.

**Status:** decided on 2026-12-15 by the owner.

## Context

D49 says we are the vendor, with our own style for the desktop and for the apps we ship. D55 says that on Linux we build the controls ourselves. Until now the proofs drew boxes and text; there was no component set and no design language. The reference app is built with React and Tiwi-style styled components (D57), so its components are already written in the form our framework is to support.

## Options considered

- **Design a new look from nothing.**
- **Adopt the renderer's own component kit.** It would expose the renderer (against D58).
- **Start from the reference app's core components for look (chosen),** and grow the library from there.

## Why

The owner's words: "A rich component library. Let's start by taking inspiration from the [reference app's] core components for look." It is a starting point chosen by the owner; no further reason was given.

## Costs and accepted consequences

- The reference is a web app: some of what it does relies on CSS that a self-drawing renderer does not have, and must be re-expressed or added to the renderer's side.
- Only the look and the generic components are taken. The reference app's product-specific components, its name and its code are not part of this repository.
- The design language still has to be written down (tokens, components, states) before it can be called ours.

## Supersedes and superseded by

Builds on D49, D55, D57 and D58.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8
