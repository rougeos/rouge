---
id: D29
title: Delegated agents may push to a named work branch
status: decided
date: 2026-12-10
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
specs: []
---

# D29: Delegated agents may push to a named work branch

A delegated agent may commit and push to a work branch named in its brief, from its own git worktree. The main branch stays the orchestrator's alone.

**Status:** decided on 2026-12-10 by the orchestrator. A working rule. It refines [D16](D016-who-commits.md).

## Context

Under [D16](D016-who-commits.md), delegated agents did not commit or push at all. Work that has to run in GitHub Actions, such as image builds, needs a pushed branch.

## Why

So that delegated work can run in GitHub Actions.

## Costs and accepted consequences

The rule is bounded: only the branch named in the brief, only from the agent's own worktree inside the project's build folder, and never a force-push.

## Supersedes and superseded by

Refines [D16](D016-who-commits.md).

## Where the detail lives

[AGENTS.md](../AGENTS.md), section "How work is organized".
