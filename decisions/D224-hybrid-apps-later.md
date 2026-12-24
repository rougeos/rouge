---
id: D224
title: Hybrid apps are not built for now; an app is all TSX or all Rust
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D228]
refines: [D58]
specs:
  - kit/docs/proposals/hybrid-components.md
  - specs/13-app-framework.md
---

# D224: Hybrid apps later

An app is written wholly in TSX or wholly in Rust for the time being. Mixing the two in one app, with components written in Rust and used typed from TypeScript, is not built now, and its shape is not chosen now.

**Status:** decided on 2026-12-22 by the owner, answering task T395.

## Context

The framework has two interfaces a developer may write against: a React renderer and a Rust interface (D58, D64). The owner's expected way of working was that an app could start in React and move to Rust piece by piece, which left an open question (Q77): how one app mixes the two.

On 2026-12-21 the owner asked for it to be explored: "how an app could write some components in Rust and then easily consume them fully typed on the TS side."

The study is `kit/docs/proposals/hybrid-components.md`. What a developer writes was the same in each of its options: a Rust file with a props struct, imported from TSX by its file name, its props checked by TypeScript. A throwaway prototype generated the types from the compiled Rust, and TypeScript caught nine wrong uses out of nine. Nothing was measured at run time: no bridge was built.

## Options put to the owner

Where a Rust component runs when the screen around it is TSX:

1. On the app's thread, beside React (the study's recommendation).
2. On the interface thread, in the core (what the framework's spec proposed).
3. As WebAssembly on the app's thread.

## The decision

None of them, for now. The owner: "Let's not do this for now. We'll tackle hybrid apps later. We can support full Rust or full TSX for the time being, and find the correct shape for hybrid once we have more miles on the framework."

## Why

The owner's reason is in the answer: the right shape is better found once the framework has been used more.

## What it costs, and what is accepted

- An app cannot move from TSX to Rust piece by piece until this is taken up again. It is one or the other.
- The Rust interface itself is not built yet either (D203 put it later, "when we've built confidence"), so nothing that exists is blocked by this.
- The study stays in the repository as the starting point for when the question is opened again. Its options and its lean are not decisions.

## Links

- `kit/docs/proposals/hybrid-components.md` (the study).
- Task T395. Question Q77. Decisions D58, D64, D203.
