---
id: D52
title: UI is written in TSX or Rust; separate UI languages are disfavoured
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
  - specs/11-ui-framework-survey.md
---

# D52: UI is written in TSX or Rust; separate UI languages are disfavoured

App UI is written in TSX or in Rust. A Rust macro for UI is acceptable only if the editor gives autocomplete and type checking inside it. A separate UI language is disfavoured, but a candidate that uses one is not ruled out on that ground alone.

**Status:** decided on 2026-12-14 by the owner.

## Context

D41 asked for "UI in code (not separate DSL)". A survey of frameworks ([specs/11](../specs/11-ui-framework-survey.md)) then found Exact, whose views are written in its own small typed language while logic stays in TypeScript or Rust, and asked whether D41 excludes it (Q73). Several Rust candidates also write UI inside macros, such as `rsx!`, and editor support inside macros varies a great deal.

## Options considered

- **Hold D41 strictly:** any separate UI language excludes a candidate.
- **Relax it:** accept a small typed UI language.
- **State the bar by what the developer gets (chosen):** TSX is fine; Rust macros are fine if autocomplete and type checking work inside them; separate languages count against a candidate without excluding it.

## Why

A preference of the owner's, in their words: "I'm not the biggest fan of DSLs in general. TSX is acceptable. Rust macros might be acceptable if they provide autocomplete and typecheck. Some don't pass that bar." On Exact: "Let's not completely take out Exact." 

## Costs and accepted consequences

- Every Rust candidate that uses a UI macro must be tested for autocomplete and type checking in an editor before it can be chosen. A macro that fails is treated like a separate language.
- Exact stays a candidate, marked down for its UI language.
- "Might be acceptable" leaves the owner free to reject a macro that passes the test on paper but is unpleasant in use.

## Supersedes and superseded by

Refines D41 (React-like developer experience). Closes Q73.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.12
- [specs/11-ui-framework-survey.md](../specs/11-ui-framework-survey.md)
- [specs/open-questions.md](../specs/open-questions.md), Q4 and Q72
