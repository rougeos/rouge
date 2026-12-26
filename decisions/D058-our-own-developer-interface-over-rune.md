---
id: D58
title: Our own developer interface, with Rune as the renderer underneath
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D224]
specs:
  - specs/13-app-framework.md
  - specs/02-desktop-environment.md
---

# D58: Our own developer interface, with Rune as the renderer underneath

The app framework is ours at every layer a developer touches: a React renderer, a new Rust interface, and a component library, all with Tiwi-style styling (D57). Rune draws underneath and is not exposed. The renderer may be changed, or may differ by platform, later; for now the work targets Rune only.

**Status:** decided on 2026-12-15 by the owner.

## Context

Ten UI frameworks were tested (specs/02, section 10). Two were left: Rune, a self-drawing Rust framework that was the strongest on Linux, and Native Shell, which was stronger on macOS text and accessibility but has no Linux backend without GTK (D54). Both are about two months old. Rune takes no outside contributions.

Proofs had shown that the layer above the renderer can be ours: unmodified React drives Rune through a nine-operation protocol with Tailwind classes compiled at build time (section 10.22), and the same React drives Native Shell in about 400 lines (section 10.26).

The owner's concern about Rune was not the cost of carrying patches: "it's such a recent framework without a lot of people behind it. Makes me wonder if we should base it off their work or just do our own thing altogether."

## Options considered

- **Adopt Rune's own Rust interface** as what developers write against. Ties every app, and the shell, to Rune.
- **Adopt Native Shell** and write a Linux backend for it (estimated at 45,000 to 65,000 lines), accepting its signals model and embedded JavaScript engine.
- **Write our own renderer now** on shared libraries (winit, Taffy, Parley, Vello, AccessKit). A sizing proof was started; its result was not in when this was decided.
- **Our own developer interface over Rune (chosen):** we own the React renderer, the Rust interface and the components; Rune is a replaceable part.

## Why

The owner's words: "This way we own 100% the developer interface, and Rune is just the renderer underneath. We could even have the NativeShell renderer on Mac and the Rune renderer on Linux. But for now let's focus on Rune." And, confirming the orchestrator's summary of the approach: "we can change renderer if at some point that becomes a problem."

What is to be built first, in the owner's words: "A react renderer that drives Rune with Tiwi support. A new Rust interface that drives Rune with Tiwi support. A rich component library."

How the owner expects it to be used: "I think the process will often be that we start with React for quick prototyping and iteration speed, and maybe port more and more of it to rust over time. We might want to have some sort of story for hybrid apps, where components can be shared."

## Costs and accepted consequences

- We build and maintain two interfaces (React and Rust), the protocol between them and the renderer, and the component library. The Rust interface is new work: Rune's own Rust interface is not what we expose.
- The renderer stays replaceable only if nothing specific to Rune appears in our interfaces, and if a conformance suite defines what any renderer must do. This is a standing rule for the framework's design.
- Rune remains a young dependency from a small team that takes no contributions. Fixes we need there (accessibility order and list positions on macOS, bounce scrolling, a Linux threading change) are requests to its owner or patches we carry.
- On macOS, Rune met the accessibility and native-text requirements (D53, D56) less well than Native Shell in the tests so far. A different renderer on macOS stays possible and is not being worked on.
- Not settled by this decision: the model of the Rust interface, how hybrid apps share components, the framework's name, and the compositor (the other half of Q4).

## Supersedes and superseded by

Answers the UI toolkit half of Q4 and Q75. Builds on D41, D50, D52 and D57. The runtime for the React side is D59; the component library's starting point is D60.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md)
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), sections 10.20 to 10.26
- [specs/open-questions.md](../specs/open-questions.md), Q4, Q75, Q77 to Q79
