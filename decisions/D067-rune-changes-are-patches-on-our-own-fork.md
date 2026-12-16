---
id: D67
title: Changes to Rune are carried as patches on our own fork
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D67: Changes to Rune are carried as patches on our own fork

What we need changed in Rune we change ourselves, as commits on a branch of our own fork that is rebased on upstream from time to time. We make no requests to Rune's maintainers for now.

**Status:** decided on 2026-12-15 by the owner.

## Context

Rune is the renderer under our framework (D58). Its maintainers take no pull requests; they ask for issues, which their own agents act on. We already need changes: a Linux threading change, and on macOS several text, accessibility and scrolling fixes (specs/13, section 10). Continuous-curvature corners (D62) may be another.

## Options considered

- **Ask Rune's maintainers** by opening issues.
- **Patch files in our repository,** applied at build time.
- **Our own fork with a branch of patches, rebased on upstream from time to time (chosen).**

## Why

The owner's words: "Only patches for now. We can fork the repo and have our own branch that we rebase on upstream from time to time." Earlier the owner had said that maintaining patches was not what worried them about Rune.

## Costs and accepted consequences

- Each rebase onto a fast-moving upstream can conflict with our patches; the cost grows with the number and size of patches.
- Our needs are not put in front of Rune's maintainers, so nothing we fix is fixed upstream.
- The fork is public, under our organisation.

## Supersedes and superseded by

Builds on D58. Replaces the patch-files arrangement first written into the framework spec.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 10
