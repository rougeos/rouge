---
id: D5
title: Virtual, invisible desktops for agents
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D437]
specs:
  - specs/02-desktop-environment.md
  - specs/05-agent-runtime.md
---

# D5: Virtual, invisible desktops for agents

Each agent can have a desktop of its own that nobody sees unless they choose to watch it. Agents work there instead of on the user's screen.

**Status:** decided on 2026-12-10 by the owner. The design is a proposal in [02-desktop-environment.md](../specs/02-desktop-environment.md) section 5 and [05-agent-runtime.md](../specs/05-agent-runtime.md) section 2.

## Context

The founding brief says each agent has its own environment with its own desktop, rendered in software, not in a virtual machine. An agent that uses graphical apps on the user's own screen would take over the pointer and keyboard and fight the person for them.

## Options considered

The decision itself had no recorded alternatives beyond agents sharing the user's screen. For the design, the desktop analysis compared:

- one compositor with many hidden outputs, one per agent;
- one compositor process per agent desktop, run from the same program in a headless mode (recommended, because it isolates agents from the user's session and from each other, and a crash ends one agent desktop rather than the user's session).

## Why

The owner: "we'll need to support virtual invisible desktops for the agents," stated together with the agent-first requirement ([D4](D004-agent-first-desktop.md)).

## Costs and accepted consequences

- Every agent desktop costs memory and, when it draws, CPU or GPU time. The proposal sends frames only when something changed, so an idle desktop should cost almost nothing; this is to be measured.
- The user needs a way to watch an agent desktop live, take control, hand it back, and scrub back through what the agent did. That is work in the compositor and the agent manager.
- Rendering: the brief said software rendering. The owner later made rendering GPU-first with CPU rendering as a required fallback (D40, recorded with the desktop decisions). How much GPU access agent desktops get is open (Q64), as is the renderer used without a GPU (Q61, Q62).

## Supersedes and superseded by

Nothing.

## Where the detail lives

- [02-desktop-environment.md](../specs/02-desktop-environment.md) section 5: two designs, rendering, watching and taking over, cost per desktop.
- [05-agent-runtime.md](../specs/05-agent-runtime.md) section 2, "The per-agent desktop": the compositor runs inside the agent's container.
