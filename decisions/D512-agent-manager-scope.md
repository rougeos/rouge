---
id: D512
title: Usage, system actions and background work in the agent manager
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D6]
specs:
  - specs/17-first-party-apps.md
---

# Usage, system actions and background work in the agent manager

Reuse the reference app’s usage reporting in the agent manager and pursue automatic switching between subscriptions as a limit approaches. Expose selected system actions through the Model Context Protocol (MCP) and include background tasks in the same app.

**Decided on 2026-12-23 by the owner**, answering T607. This sets product goals. Provider support and permission to switch remain open.

## Context

The manager supports multiple harnesses. The desktop review in T607 raised three needs. People want to see how much usage remains, give an agent access to specific desktop actions and let work continue in the background.

## Options and reason

The review proposed a common usage display and making every desktop and Settings action available as a structured command. The owner chose to reuse the existing usage system and asked to add switching as limits approach. The owner specified a subset of system actions and placed background work in the agent app, outside the launch requirements.

## Consequences

T746 must distinguish known limits from missing readings. Before any automatic switch, check provider support and terms, account isolation and continuity of the work. Q22 remains open. T747 covers the actions available through MCP and their permissions. T748 covers how people can see and stop background work.

This extends D6 and supersedes no decision. See the [first-party apps](../specs/17-first-party-apps.md), [agent runtime](../specs/05-agent-runtime.md) and [open questions](../specs/open-questions.md).
