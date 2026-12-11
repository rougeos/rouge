---
id: D4
title: The desktop is agent-first
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
  - specs/05-agent-runtime.md
---

# D4: The desktop is agent-first

AI agents must be able to use the desktop's interface far more easily than they can on existing desktops. The desktop is designed for them as well as for people.

**Status:** decided on 2026-12-10 by the owner. This settles the requirement; the design that meets it is a proposal in [02-desktop-environment.md](../specs/02-desktop-environment.md) section 4.

## Context

The founding brief makes a first-class app for managing AI agents one of the seven pillars. Agents that work on a computer today mostly look at screenshots and click at coordinates, or read accessibility trees that are incomplete and, on Linux under Wayland, cannot report where things are on screen. Both are slow and error-prone ([02-desktop-environment.md](../specs/02-desktop-environment.md) section 4.1).

## Options considered

- Leave agents to the existing methods (screenshots and pointer clicks, plus whatever accessibility data apps expose).
- Build the desktop so that it exposes its interface to agents directly.

## Why

The owner wants "something that is also agent first so that they can much more easily interact with the UI."

## Costs and accepted consequences

The proposed design, not yet decided, shows what this asks of the desktop:

- One semantic tree of the interface per desktop, held by the compositor, in the AccessKit format. The same tree serves screen readers, so accessibility and agent support are one piece of work.
- Stable identifiers on every interactive widget of our own toolkit, enforced at build time.
- App commands that agents can call directly, events they can wait on, a command-line tool and an MCP server per desktop.
- Bridges for third-party GTK, Qt and Chromium apps, with screenshots as the fallback.

This weighs on the choice of UI toolkit (Q4): a toolkit without good accessibility support cannot meet it.

## Supersedes and superseded by

Nothing. [D5](D005-invisible-agent-desktops.md) is its companion: agents get desktops of their own.

## Where the detail lives

- [02-desktop-environment.md](../specs/02-desktop-environment.md) section 4: how agents drive interfaces today and what this desktop should expose.
- [05-agent-runtime.md](../specs/05-agent-runtime.md) section 2: how an agent's desktop is reached from inside its container.
