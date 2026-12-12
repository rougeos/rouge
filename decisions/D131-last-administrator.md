---
id: D131
title: The last administrator cannot wipe their own account; a machine no administrator can open is reinstalled; wiping leaves backups alone
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/04-state-model.md
  - specs/20-backup.md
---

# D131: The last administrator cannot wipe their own account; a machine no administrator can open is reinstalled; wiping leaves backups alone

Three rules about removing accounts:

1. The last administrator of a machine cannot wipe their own account until another account has been made an administrator.
2. If no administrator can sign in, the machine cannot be factory-reset from inside the OS. The way out is to reinstall it from installation media.
3. Wiping an account does nothing to that user's backups outside the machine.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's proposal. It closed open question Q116.

## Context

[D112](D112-administration.md) says each user can wipe their own account and only administrators can factory-reset the machine. [D128](D128-wipe-own-account.md) says wiping means removing the account and all its data. Together they left three gaps: an only administrator who wipes themselves leaves a machine with no administrator; a machine whose administrators have all lost access cannot be reset by anyone; and nothing said whether "all associated data" reaches backups kept on an external drive or a storage service ([D116](D116-backup-design.md)).

## Options considered

1. **The last administrator may wipe their own account.** The machine is then left with ordinary users only and no one who can administer or reset it.
2. **The last administrator must name another administrator first** (proposed). If there is no other account, the action to use is the factory reset.
3. For a machine no administrator can open: **reinstall from installation media** (proposed), or some recovery route inside the OS that works without an administrator, which would also be a way around the administrator rule.
4. For backups: **leave them alone** (proposed), or delete them with the account.

The question put to the owner was: "the last administrator may not wipe their own account without naming another first; a machine no administrator can open is reinstalled from USB; wiping an account leaves its off-machine backups alone."

## Why

The owner: "Yes for Q116, that sounds good." No further reason was recorded.

The orchestrator's reasons for the proposal: a machine should always have someone who can administer and reset it; a reset route that needs no administrator would undo [D112](D112-administration.md); and a backup exists to outlive what happens on the machine, so removing an account there should not reach it. A user who wants their backups gone deletes them as a separate, deliberate action.

## Costs and accepted consequences

- A sole user who wants to leave no trace uses the factory reset, not the wipe.
- Reinstalling from media must exist as a designed, documented route. It is not designed yet. Because each user's folder is encrypted with that user's own key ([D28](D028-verified-os-encrypted-users.md)), a reinstall gives no access to the folders it replaces.
- After a wipe, the user's backups still exist wherever they were stored, still encrypted, until the user removes them. The backup tool needs a way to delete a backup set without the account that made it.

## Supersedes and superseded by

Supersedes nothing. It refines [D112](D112-administration.md) and [D128](D128-wipe-own-account.md).

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 10 (reset and removal as exact operations).
- [20-backup.md](../specs/20-backup.md) for backups.
