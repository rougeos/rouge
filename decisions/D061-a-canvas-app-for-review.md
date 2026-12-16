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

## Refinement, 2026-12-15: a second way to open it, natively on macOS

After using the canvas in the VM, the owner found its limits: no Retina resolution as first set up, no GPU rendering (the renderer's GPU paths fail in that VM), and a trackpad that reaches the guest as a mouse, without smooth scrolling or pinch. The owner then agreed to a native macOS build as a second way to open the canvas, on one condition: "we could run it on mac but in pure renderer mode, without using AppKit at all", "so that it's like running on Linux". So on macOS the canvas draws everything with our renderer as it does on Linux (its own controls, text fields, scrolling and fonts), and the platform supplies only the window, the graphics surface and raw input. The VM remains the place to see the canvas on Linux itself. This does not bring forward macOS support for apps, which stays later in the plan.

## Refinement, 2026-12-15: an interface for agents is part of the canvas

The owner, after reviewing the first canvas: "make sure you have a built in API in the canvas so that agents can easy screenshot any part and easily adjust things when they don't look right." Agents do most of the design work here, so the canvas is their instrument as much as the owner's: it must let an agent picture any part of any entry, measure it, try a change and look again, quickly and without going through the screen. The shape of that interface is in spec 13, section 8.1.

## Supersedes and superseded by

Replaces the gallery planned in the framework spec. Builds on D58 and D60.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8.1
