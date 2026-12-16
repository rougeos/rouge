---
id: D66
title: The desktop shell is written in Rust eventually, and prototyped in TypeScript
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D66: The desktop shell is written in Rust eventually, and prototyped in TypeScript

The desktop shell will be written in Rust in the end. It may be prototyped with the framework's React interface first.

**Status:** decided on 2026-12-15 by the owner.

## Context

The vision asks for a desktop environment in Rust. D58 gives the framework two interfaces, React and Rust, and the owner expects work to start in React for iteration speed and move to Rust. The React interface carries a Node runtime (D59), which costs memory and start-up time that a shell should not pay permanently.

## Options considered

- **Rust from the first line.**
- **TypeScript permanently.**
- **Rust eventually, prototypes in TypeScript (chosen).**

## Why

The owner's words: "Shell will be written in Rust eventually, but we can prototype in TS for now for quicker iteration time."

## Costs and accepted consequences

- Shell prototypes are written twice, once in each language, unless the hybrid mechanism (Q77) lets them move piece by piece.
- The Rust interface must be good enough for the shell before the shell can be finished.

## Supersedes and superseded by

Builds on D58 and D64.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), sections 5 and 6
