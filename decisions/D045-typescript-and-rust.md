---
id: D45
title: Support both TypeScript and Rust for app code, unless Rust alone can match hot reload
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D45: Support both TypeScript and Rust for app code, unless Rust alone can match hot reload

App code should ideally be supported in both TypeScript and Rust. Rust alone is acceptable if it can give a hot-reload developer experience similar to React's.

**Status:** decided on 2026-12-10 by the owner.

## Context

After D43 and D44, the question was whether TypeScript is the primary language for apps, an equal of Rust, or unnecessary.

## Options considered

- **TypeScript primary,** with Rust for the shell and core only.
- **Both supported (chosen as the ideal).**
- **Rust only,** if its hot reload is good enough (the stated exception).

## Why

The owner's stated position: ideally both. The reason TypeScript is wanted at all is developer experience, so if pure Rust can provide a similar hot-reload experience, the second language is not needed. This makes the decision conditional on evidence, and each framework proof was asked to measure the same thing: the time from saving an edit to seeing it, and whether state survives, for a styling change, a logic change and a change to a component's state.

## Costs and accepted consequences

- The answer rests on measurements. So far: with the available Rust hot-patching tool, hot reload did not work on Xilem and worked only partly on GPUI. Results for Dioxus Native, the framework that tool was built for, and for React on Node.js were still being reviewed when this record was written.
- If both languages are supported, the costs listed in D43 apply.

## Supersedes and superseded by

Refines D43. The measurements and the resulting choice are tracked as Q60.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10
- [specs/open-questions.md](../specs/open-questions.md), Q60
