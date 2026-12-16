---
id: D61
title: A canvas app is where prototypes and the design system are reviewed
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D61: A canvas app is where prototypes and the design system are reviewed

Alongside the framework we build a simple canvas host app that displays arbitrary components with fake data and hot reload. Prototypes and the core design system are reviewed there, before full apps are built.

**Status:** decided on 2026-12-15 by the owner.

## Context

D58 starts the framework: a React renderer, a Rust interface and a component library (D60) whose look is to be agreed with the owner. The framework spec had planned a gallery of the library's components. The owner asked for something broader: a place to look at any component or prototype, not only the library's.

## Options considered

- **A gallery of the component library only,** as first planned.
- **Review inside each app as it is built.** Design questions would then surface late, inside app work.
- **A canvas host app for arbitrary components with fake data and hot reload (chosen).**

## Why

The owner's words: "let's make sure we build a simple canvas host app that can display arbitratry components with fake data and hot reload. That will be the environment we use to review prototypes, the core design system, and so on, so that we align as much as possible before building full apps."

## Costs and accepted consequences

- The canvas is built early, before the component library, and becomes part of the framework's tooling that we maintain.
- The owner uses it in a Linux virtual machine on their own computer. The orchestrator had first assumed it must run natively on macOS, which would have brought the macOS build forward; the owner corrected this the same day: "We can run it in a VM, it doesn't 100% need to run on macOS." So the macOS work keeps its place in the plan, and the canvas needs a way to show a Linux window on the owner's screen and to pick up edits made to the files on the host.
- Components shown in the canvas need fake data that stands in for an app's database and services.

## Supersedes and superseded by

Replaces the gallery planned in the framework spec. Builds on D58 and D60.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8.1
