---
id: D113
title: Before anyone signs in, only time sync and OS updates run
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D453, D458]
specs:
  - specs/04-state-model.md
---

# D113: Before anyone signs in, only time sync and OS updates run

When the machine is on and nobody has signed in, the only things allowed to run over the network are time sync and OS updates. Nothing belonging to a user runs, agents included.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. It closed open question Q50. [D453](D453-a-small-server-says-whether-a-computer-is-online.md) adds one thing: the setup of a new computer may have the network asked whether it wants a sign-in page.

## Context

Wi-Fi networks are shared by the whole machine ([D35](D035-share-wifi-bluetooth.md)), so with a saved network in range, or a cable, the machine can be online before anyone signs in. The question was what may use that.

Each user's folder is encrypted and opens only when they sign in ([D28](D028-verified-os-encrypted-users.md)), and each user's apps and agents live inside it ([D34](D034-no-shared-cache.md)). So nothing of a signed-out user's can run in any case. What was left to decide was machine-level activity.

The proposal ([04-state-model.md](../specs/04-state-model.md) section 7, case H7) allowed time sync and checking for, downloading and staging OS updates, and nothing belonging to a user: no agents, no sync, no VPN, no app updates. Firmware metadata could wait for a signed-in user, and the product image listens on no network port.

The question put to the owner was: "Only OS updates and time sync run. Recommended: yes."

## Options considered

1. **Nothing over the network before sign-in.**
2. **Time sync and OS updates only.** Recommended.
3. **More machine-level activity**, such as firmware metadata. Not proposed.

## Why

The owner: "Yes." No reason was recorded beyond accepting the recommendation.

## Costs and accepted consequences

- After a restart, a user's agents wait until that user signs in. A one-time "restart and resume" for updates is a separate open question (Q49).
- Apps update only while their user is signed in ([D34](D034-no-shared-cache.md)).
- The proposal also listed connectivity checks, by which the network manager detects a captive portal, as allowed. The decision names only time sync and OS updates; whether such checks are allowed was not settled. [D453](D453-a-small-server-says-whether-a-computer-is-online.md) settles it: for the setup of a new computer yes, at the sign-in screen no.
- Not tested: the proof step that checks only time sync and update services run before sign-in ([04-state-model.md](../specs/04-state-model.md) section 14) has not been run.

## Supersedes and superseded by

Supersedes nothing. It closed open question Q50.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 7, case H7, and section 1.5 (boot to desktop).
