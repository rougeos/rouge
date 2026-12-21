---
id: T064
title: Choose: where the OS agents run when the Mac is off the network
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T22:07Z
---

## Goal

Measured on 2026-12-17: the agents and the coordinator's own session run on the owner's Mac. From about 02:30 to 05:05 UTC the Mac was off the network.

One agent was stopped by a network error, another could not act on two builds that had finished and passed, and nothing was merged or measured: about two and a half hours in which GitHub's builds went on and nobody read them.

Builds on GitHub and the lab machine do not need the Mac; the agents that drive them do.

The limit lifts if the OS agents run on a machine that is always on the network: the dedicated build machine the owner mentioned, or cloud sessions.

## Choice

Where should the OS coordinator and its agents run so that work continues while the Mac is off the network?

1. On the dedicated build machine, when it arrives; accept the stops until then
2. In cloud sessions now
3. Leave it as it is

Lean: 1

## Answer

- 2026-12-17T22:05Z wrote: Leave it as it is for now.

## Log

- 2026-12-17T05:12Z asked: Where should the OS coordinator and its agents run so that work continues while the Mac is off the network?
  - (1: On the dedicated build machine, when it arrives; accept the stops until then; 2: In cloud sessions now; 3: Leave it as it is)
- 2026-12-17T22:05Z answered: Leave it as it is for now.
- 2026-12-17T22:07Z The owner's answer, 2026-12-17: 'Leave it as it is for now.'
  - So the OS coordinator and its agents stay on the owner's Mac; work stops while the Mac is off the network and picks up after, and builds on GitHub Actions and the lab machine carry on meanwhile.
  - The coordinator keeps counting what the stops cost
- 2026-12-17T22:07Z done
