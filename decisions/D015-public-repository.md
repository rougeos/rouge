---
id: D15
title: The repository is public
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/01-base-system.md
  - specs/06-build-pipeline.md
---

# D15: The repository is public

The repository `rougeos/rouge` is public.

**Status:** decided on 2026-12-10 by the owner. It changes the "private for now" part of [D12](D012-repository-name.md).

## Context

The owner first said to keep the repository private, then: "Actually no. Make it public."

## Why

No reason was recorded.

## Costs and accepted consequences

- Everything written in the repository is public: specs, decision records, notes and commit messages. The working rules forbid secrets, personal details and local machine paths in tracked files.
- GitHub's hosted arm64 runners are free for public repositories, which the build plans had depended on ([01-base-system.md](../specs/01-base-system.md) section 5, [06-build-pipeline.md](../specs/06-build-pipeline.md) section 5). This is a consequence noted in the specs, not a reason the owner gave.

## Supersedes and superseded by

Changes the visibility stated in [D12](D012-repository-name.md).

## Where the detail lives

[AGENTS.md](../AGENTS.md).
