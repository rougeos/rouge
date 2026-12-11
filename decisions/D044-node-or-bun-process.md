---
id: D44
title: A TypeScript app is an ordinary Node.js or Bun process
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D47]
specs:
  - specs/02-desktop-environment.md
---

# D44: A TypeScript app is an ordinary Node.js or Bun process

A TypeScript app runs as an ordinary Node.js (or Bun) process, with full system APIs and interoperability, and renders its UI through our Rust framework.

**Status:** refined on 2026-12-10 by the owner. Refined by D47.

## Context

D43 pointed at React Native as the model. React Native runs app code in its own restricted JavaScript environment, which is not Node.js.

## Options considered

- **React Native's own model:** an embedded engine with a small set of built-in APIs, and native modules for everything else.
- **An ordinary Node.js or Bun process (chosen),** with the Rust UI framework loaded into it as a native module, or reached as a separate renderer process.
- **A lightweight embedded engine.** Smaller and faster to start, with fewer system APIs. Left open by D47.

## Why

The owner's stated reason: what they dislike about React Native is that it is not Node.js, so its system APIs and interoperability are poor. An app should have the full platform available: files, network, child processes, and the package ecosystem.

## Costs and accepted consequences

- Node.js and Bun are large runtimes. Each app process pays their start-up time and memory.
- The JavaScript event loop and the rendering loop must coexist in one process. Animation, scrolling and text editing have to stay on the Rust side so the UI is smooth while JavaScript is busy.
- The runtime must be built from source for the base system and shipped to sandboxed apps.

## Supersedes and superseded by

Refines D43. Qualified by D47: if Node.js proves too heavy, a lighter runtime is acceptable.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), sections 10 and 11
