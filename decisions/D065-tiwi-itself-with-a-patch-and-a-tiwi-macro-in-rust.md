---
id: D65
title: Tiwi itself, with a patch, in TypeScript; a tiwi macro in Rust
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D65: Tiwi itself, with a patch, in TypeScript; a tiwi macro in Rust

The TypeScript side uses the Tiwi library itself, with a small patch that we carry until its shape is settled and it can go upstream. The Rust side gets a new macro of the same name.

**Status:** decided on 2026-12-15 by the owner.

## Context

D57 asks for Tiwi-style styled components in TypeScript and Rust. The proof (specs/02, section 10.29) showed two ways for TypeScript: a compatible library of ours, or Tiwi's own code with one change (its class merge becomes a parameter and a new entry point exports its builder; about 120 lines of difference). For Rust the proof built a macro, there called `styled!`.

## Options considered

- **A compatible library of ours** in the framework's repository.
- **Tiwi itself with a patch (chosen),** to be offered upstream later.
- **Changing Tiwi upstream first.**

## Why

The owner's words: "Let's do tiwi + patch for now, and we'll upstream once we're sure of the shape. On the rust side let's create a new tiwi function for this."

## Costs and accepted consequences

- We carry a patched copy of Tiwi until the change is upstream, and must keep it in step with Tiwi's releases. As built: a vendored copy of version 4.0.0 with the patch kept beside it as a file, since the published package holds only compiled bundles that a patch cannot be applied to cleanly; a script checks that the copy equals upstream plus the patch.
- The Rust macro is named `tiwi`, so both languages use one name for the same idea.

## Supersedes and superseded by

Refines D57. Answers the library question of Q76.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 7
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.29
