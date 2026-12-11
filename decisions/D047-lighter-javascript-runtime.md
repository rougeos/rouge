---
id: D47
title: A lighter JavaScript runtime is acceptable if Node.js is too heavy
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D47: A lighter JavaScript runtime is acceptable if Node.js is too heavy

If Node.js proves too heavy, TypeScript apps may run on a lighter JavaScript runtime designed for instant start. The runtime is chosen by measurement, trading start-up time and memory against system APIs and interoperability.

**Status:** decided on 2026-12-10 by the owner.

## Context

D44 asked for an ordinary Node.js or Bun process so that apps have full system APIs. About twenty apps may be open at once, and each would carry its own runtime.

## Options considered

- **Node.js or Bun regardless of cost.**
- **A lightweight runtime regardless of what it lacks.**
- **Decide by measurement (chosen):** compare Node.js, Bun, Deno and at least one instant-start runtime on start-up time, memory for one and several apps, and what each gives up.

## Why

The owner's stated reason: if Node.js is too heavy, a runtime designed for instant start is fine. The objection in D44 was to poor system APIs and interoperability, not to any particular engine, so the two concerns are weighed against each other with numbers.

## Costs and accepted consequences

- A lighter runtime usually means less of the Node.js API, weaker package compatibility, and its own way of loading native modules.
- The comparison has to be made and kept current as runtimes change.

## Supersedes and superseded by

Qualifies D44. Constrained by D48, which makes start-up time and memory selection criteria.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10
