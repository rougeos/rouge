---
id: D40
title: GPU-first rendering, with CPU rendering as a required fallback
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

# D40: GPU-first rendering, with CPU rendering as a required fallback

The user's desktop and agent desktops are as GPU-accelerated as possible. Rendering on the CPU alone must still work, so the same desktop, or a single app, can run for agents in the cloud where there is no GPU.

**Status:** decided on 2026-12-10 by the owner.

## Context

The original brief described agent desktops as software rendered. The first desktop analysis took that literally and treated CPU rendering as the constraint that dominates the choice of UI framework: every first-party app would run many times over inside agent desktops with no GPU, so a framework whose only path was the GPU was excluded. That removed GPUI from the shortlist and shaped the recommendation.

The owner then clarified what the requirement was for.

## Options considered

- **CPU rendering everywhere for agents.** Agent desktops never use the GPU. One code path for agents, and a busy agent cannot stall the user's display.
- **GPU-first with a CPU fallback (chosen).** Use the GPU wherever one exists, for the user and for agents, and keep a working CPU path.
- **GPU only.** Not considered acceptable, because agents must be able to run on cloud machines without a GPU.

## Why

The owner's stated reason: the CPU requirement exists only so that the same desktop experience, or a limited single-app experience, can run for agents in the cloud. It was never meant to keep agents off the GPU on a machine that has one. Ideally everything is as GPU-accelerated as possible.

## Costs and accepted consequences

- Both rendering paths must be kept working and tested, in the compositor and in the UI framework.
- Frameworks that render only on the GPU are candidates again, provided they run acceptably on software GPU emulation or gain a CPU path.
- Giving agent desktops the GPU has two costs that are still open: a busy agent can stall the user's display, and a GPU device inside an agent's container exposes the GPU driver to code the agent runs. How much GPU agents get by default is open question Q64.
- Without a GPU, the plain CPU renderer in the compositor has no rounded corners or shadows today (Q61, Q62).

## Supersedes and superseded by

Supersedes the reading of the original brief that agent desktops are always software rendered. Closes open question Q24.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), the note at the top and sections 5.2 and 10
- [specs/05-agent-runtime.md](../specs/05-agent-runtime.md)
