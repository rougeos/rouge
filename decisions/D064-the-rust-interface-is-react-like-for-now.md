---
id: D64
title: The Rust interface is React-like, for now
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D64: The Rust interface is React-like, for now

The framework's Rust interface uses React's model: components are functions that re-run, with local state. This holds for now.

**Status:** decided on 2026-12-15 by the owner, provisionally.

## Context

D58 asks for a new Rust interface that is ours. Rune's own Rust interface is in the style of Elm: one state value for the whole app, one pure function from that state to the interface, handlers that change the state, and no component with state of its own; memoisation is added by hand. The owner expects apps to start in React and move to Rust piece by piece (D58).

## Options considered

- **Rune's model,** exposed as it is or wrapped.
- **Fine-grained signals,** where a component runs once and bindings update what changed.
- **React's model (chosen for now):** components that re-run, local state held in small copyable handles, elements written with builder methods.

## Why

The owner's words: "Let's go for React-like for now." The orchestrator's argument for proposing it was that the same model on both sides makes a port from TypeScript to Rust close to mechanical, for a person or an agent.

## Costs and accepted consequences

- A runtime of ours sits between the app's Rust code and the renderer: it holds component state, re-runs components and compares element trees. It is new work and has a cost per update that Rune's own model does not have.
- The choice is provisional by its wording; a prototype comes first.

## Supersedes and superseded by

Answers Q78 for now. Builds on D41, D52 and D58.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 5
