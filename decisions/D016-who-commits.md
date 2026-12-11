---
id: D16
title: The orchestrator commits; delegated agents do not
status: refined
date: 2026-12-10
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: [D29]
specs: []
---

# D16: The orchestrator commits; delegated agents do not

The orchestrator agent commits and pushes the specs and other work. Agents it delegates to do not commit or push.

**Status:** decided on 2026-12-10. A working rule set by the orchestrator after the owner approved committing the specs. Refined by [D29](D029-work-branches.md), which lets delegated agents push to a named work branch.

## Context

The project's work is planned by an orchestrator agent and carried out by delegated agents. Once the owner approved committing the specs, someone had to own the repository's history.

## Why

The rule as written is that the orchestrator commits after reviewing delegated work, so nothing lands without that review. No further reason was recorded.

## Costs and accepted consequences

Delegated work cannot run in GitHub Actions on its own, because that needs a pushed branch. [D29](D029-work-branches.md) addresses this.

## Supersedes and superseded by

Refined by [D29](D029-work-branches.md).

## Where the detail lives

[AGENTS.md](../AGENTS.md), section "How work is organized".
