---
id: D8
title: Delegated work goes to Claude 5.5 agents; Codex is the escape hatch
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs: []
---

# D8: Delegated work goes to Claude 5.5 agents; Codex is the escape hatch

Implementation and research tasks are delegated to Claude 5.5 agents by default. Codex is used when work is stuck or not making progress, or for a review or a second look.

**Status:** decided on 2026-12-10 by the owner. An operational decision about how the project is run.

## Context

The project is run by its owner with AI agents: an orchestrator agent plans the work, writes the specs and delegates; other agents implement and research. The question was which agents to delegate to. The owner: "Let's default to 5.5 for most tasks for now. Codex is more of an escape hatch when we're stuck, not making progress, want a review, want another look at things."

## Why

Codex's role was given: an escape hatch and a second opinion. No reason was recorded for the default choice itself.

## Costs and accepted consequences

None recorded.

## Supersedes and superseded by

Nothing.

## Where the detail lives

The working rules for agents, in [AGENTS.md](../AGENTS.md).
