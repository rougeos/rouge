---
id: D59
title: Node is the runtime for the React side, for now
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D59: Node is the runtime for the React side, for now

Apps written with the React interface run in a Node process. This holds until it proves too slow.

**Status:** decided on 2026-12-15 by the owner.

## Context

D44 asks that app TypeScript run in an ordinary Node or Bun process, with their system APIs, and D47 allows a lighter runtime "designed for instant start". The optimisation round (specs/02, section 10.24) ran the same React app on Node, Bun, Deno, QuickJS-ng and JavaScriptCore. Measured on Linux with CPU painting: Node or Bun reach the first frame in 53 to 73 ms against 31 to 37 ms for an embedded QuickJS-ng, and use about 80 to 95 MB for one app against about 40 MB, with 21 to 25 MB against 11 to 13 MB for each further app. JavaScript ran three to six times slower on QuickJS-ng, which has no Node APIs, native modules or debugger.

## Options considered

- **Node (chosen for now).**
- **Bun.** Slightly less memory in its best configuration; needed garbage-collector settings to stop idle wake-ups.
- **Two tiers:** QuickJS-ng by default and Node or Bun for apps that need the full APIs. The orchestrator's lean before this decision.

## Why

The owner's words: "for now, let's use Node as the runtime for the React side. I will let you know if it's too slow." No further reason was given.

## Costs and accepted consequences

- Each React app carries a Node runtime: roughly 40 to 50 MB more than the same app in Rust, and about 20 to 35 ms more to the first frame than the lightest runtime measured.
- The React layer keeps its small runtime seam so that another runtime can be added later, but only Node is built and tested for now.
- The decision is provisional by its own wording.

## Supersedes and superseded by

Refines D44 and D47. Answers Q69 for now.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md)
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.24
