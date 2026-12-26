---
id: D6
title: The agent manager hosts Claude Code, Codex and Antigravity
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D512]
specs:
  - specs/05-agent-runtime.md
---

# D6: The agent manager hosts Claude Code, Codex and Antigravity

For now, the agent manager runs three agent programs: Claude Code, Codex and Antigravity.

**Status:** decided on 2026-12-10 by the owner. "For now" is part of the decision: the list may grow.

## Context

An agent "harness" is the program that runs an AI agent: it calls a hosted model and runs tools on the machine. The agent manager has to start, contain and show these programs, so it matters which ones it supports. The owner answered: "Mostly Claude Code/Codex/Antigravity for now."

## Options considered

None were recorded.

## Why

No reason was recorded.

## Costs and accepted consequences

From the survey of the three harnesses ([05-agent-runtime.md](../specs/05-agent-runtime.md) section 1):

- All three have a command-line mode with streaming JSON output, so the manager can drive them and show their state natively rather than reading their screens.
- Each keeps long-lived credentials in its home folder, so each agent environment needs its own home.
- Each ships its own sandbox built on Linux user namespaces, which fails or must be weakened inside our containers. Our container is the boundary; their approval prompts remain useful as policy.
- Antigravity's desktop app is the only one that needs a graphical desktop. Whether it is supported in agent desktops from the start is open (Q23).
- Whether the vendors' terms allow many parallel agents on one subscription is unverified (Q22).

## Supersedes and superseded by

Nothing.

## Where the detail lives

- [05-agent-runtime.md](../specs/05-agent-runtime.md) section 1: the three harnesses compared.
