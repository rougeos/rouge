---
id: D43
title: App code can be written in TypeScript, in the style of React Native
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D44, D45, D47]
specs:
  - specs/02-desktop-environment.md
---

# D43: App code can be written in TypeScript, in the style of React Native

Ideally the framework lets app code be written in TypeScript as well as Rust: React components that drive a native UI, not a webview, with the same reactive architecture as the Rust side.

**Status:** refined on 2026-12-10 by the owner. Refined by D44, D45, D47.

## Context

D41 asks for a React-like developer experience. In Rust, that experience is limited by compile times and by weak hot reload. The owner raised TypeScript as a way to get closer to the real thing.

## Options considered

- **Rust only.** One language and one runtime; the lightest apps.
- **TypeScript in a webview,** as Electron and Tauri do. Not wanted: the UI must be native.
- **TypeScript driving a native UI (chosen as the goal),** as React Native does: the app's components run in a JavaScript runtime and a renderer maps them onto native widgets.

## Why

The owner's stated reason: it would probably make a better developer experience easier to reach, hot reload above all. The owner called this ideal rather than required.

## Costs and accepted consequences

- A JavaScript runtime in each TypeScript app costs start-up time and memory, which pulls against D48.
- The base system's SDK ships no JavaScript runtime, so the runtime is a component we build and maintain.
- Two languages mean two component models to document and support, and a boundary between them to design.
- Whether this is worth its cost depends on measurements still being taken (Q60).

## Supersedes and superseded by

Refined by D44 (the runtime is an ordinary Node.js or Bun process), D45 (both languages, unless Rust alone can match hot reload) and D47 (a lighter runtime is acceptable).

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10
- [specs/open-questions.md](../specs/open-questions.md), Q60
