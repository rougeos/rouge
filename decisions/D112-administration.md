---
id: D112
title: Administrators manage the machine; each user can wipe their own account; only an administrator can factory-reset
status: decided
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/04-state-model.md
---

# D112: Administrators manage the machine; each user can wipe their own account; only an administrator can factory-reset

The first account on a machine is an administrator. Administrators add and remove users, rename the machine and change the update channel. Any signed-in user installs updates, joins networks and pairs devices. Each user can wipe their own account. Only an administrator can factory-reset the whole machine.

**Status:** decided on 2026-12-11 by the owner, who changed the last part of the orchestrator's proposal. It closed open question Q48.

## Context

Rouge is multi-user ([D22](D022-multi-user.md)): several people can have accounts on one machine, each with their own encrypted folder. Some actions affect everyone: adding a user, renaming the machine, choosing which update channel the OS follows, erasing the machine.

A factory reset erases every user's folder and the shared config and clears the TPM, leaving the OS as installed ([04-state-model.md](../specs/04-state-model.md) section 10).

The proposal put to the owner was: "First account is the administrator; any user installs updates and joins networks; anyone at the sign-in screen can factory-reset." The last part followed ChromeOS, where anyone with the machine in hand can erase it from the sign-in screen ("powerwash"), with a confirmation after a restart.

## Options considered

1. **The proposal:** as above, with factory reset open to anyone at the sign-in screen.
2. **The owner's change:** each account can wipe itself; factory reset of the whole machine for administrators only. Chosen.

## Why

The owner: "I think each account can wipe its own account, but only admins can factory reset the whole machine." No further reason was recorded.

The rest of the proposal was accepted as put. The orchestrator's reasons for it, from the spec: OS updates are signed by us and affect no one's data, so any signed-in user may install them; networks and devices are shared by every user ([D35](D035-share-wifi-bluetooth.md)), so any signed-in user may add them.

## Costs and accepted consequences

- **If no administrator can sign in, the machine cannot be reset from the OS.** For example, the only administrator forgot their password and lost their recovery key, or left. The remaining route is reinstalling from installation media. That route is not designed (open in [04-state-model.md](../specs/04-state-model.md) section 15).
- **What "wipe their own account" does is not designed.** The spec has two operations: resetting a user, which keeps their files in `user/` and clears their apps and settings, and removing a user, which erases their folder. Which one, or both, a user may do to their own account is open. So is whether the last administrator may wipe their own account, since the spec says the last administrator cannot be removed.
- Any signed-in user can join a network or pair a device for the whole machine, since those are shared (D35).
- How administrator status is recorded (inside each user's signed account record, with the signing key derived from the TPM) was in the proposal's background, not in the question. It stays the spec's recommendation.

## Supersedes and superseded by

Supersedes nothing. It closed open question Q48.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 7, case H5 (administrators), section 10 (reset and removal as exact operations) and section 15 (what stays open).
