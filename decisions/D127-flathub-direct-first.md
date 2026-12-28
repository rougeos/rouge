---
id: D127
title: Flathub is added through its own servers at first, beside our own registry
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D459]
specs:
  - specs/03-app-model.md
---

# D127: Flathub is added through its own servers at first, beside our own registry

At first, users' machines get Flathub apps from Flathub's own servers, added beside our own registry. Mirroring Flathub's content into our registry is left for later.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. The two app-policy questions of Q15 stay open.

## Context

The catalog includes all of Flathub ([D124](D124-all-of-flathub.md)). What was left was how users' machines reach it.

## Options considered

1. **Flathub's servers directly, beside our own registry; mirror later.** Recommended.
2. **Mirror Flathub's content into our own registry** from the start.

| | Flathub directly | Mirrored into our registry |
| --- | --- | --- |
| Running cost | Nothing to run | Storage, bandwidth and a conversion pipeline |
| Freshness | Always current | Lags upstream |
| Control | We cannot hold back a bad update | One mechanism, our own control and signatures |
| Privacy | Users' machines talk to a third party | Users' machines talk to us |
| Apps whose files may not be redistributed | Work as on Flathub | Cannot be mirrored; they need a client-side fetch that OCI remotes appear to lack (Q112, not verified) |

## Why

The owner: "Direct at first." No reason was recorded beyond accepting the recommendation; the orchestrator's reasons are the table above.

## Costs and accepted consequences

- Two kinds of app source on the machine: Flathub and our own registry.
- We cannot hold back a bad Flathub update.
- Users' machines talk to Flathub's servers.
- Whether apps needing broad access are allowed, and whether proprietary apps are in scope on day one, are still open (Q15).

## Supersedes and superseded by

Supersedes nothing. It refines [D124](D124-all-of-flathub.md).

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md) section 7 (distribution) and section 12 (open questions).
