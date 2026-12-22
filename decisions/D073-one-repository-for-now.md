---
id: D73
title: One repository for the OS, the shell and the framework, for now
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D203]
specs:
  - specs/13-app-framework.md
---

# D73: One repository for the OS, the shell and the framework, for now

The base OS, the desktop shell and the app framework stay in one repository for now. A reorganisation is expected later.

**Status:** decided on 2026-12-15 by the owner, for now. Answers Q82.

## Context

The owner asked whether the project should have one repository or at least two, since the framework is meant to be used outside our OS as well (D50). The orchestrator recommended one for now, with the framework self-contained under `kit/` so that it can be split out later with its history.

## Options considered

- **One repository (chosen, for now).** One place for specs, decisions and code; a change that crosses the framework and the shell is one change.
- **Two or more:** the framework in its own repository from the start, with its own public identity and CI.

## Why

The owner accepted the recommendation for now and expects the layout to change: "we might want to move the packages in a packages folder. I don't know. We'll probably have a lot of packages down the road, so at some point we'll need to reorg the repo, but it's fine for now."

## Costs and accepted consequences

- The framework has no repository of its own for outside developers to find yet.
- `kit/` must stay self-contained (its own workspace, tests and docs, nothing reaching into the rest of the tree) so that a later split or reorganisation is cheap.
- Whether packages move to a top-level `packages/` folder is left open.

## Supersedes and superseded by

Nothing.

## Where the detail lives

[specs/13-app-framework.md](../specs/13-app-framework.md) section 11.
