---
id: D128
title: Wiping one's own account removes it and all its data
status: refined
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D131]
specs:
  - specs/04-state-model.md
---

# D128: Wiping one's own account removes it and all its data

When a user wipes their own account, the account is removed and all data associated with it is deleted. Other accounts are not affected. The machine's Wi-Fi networks and Bluetooth devices are kept.

**Status:** decided on 2026-12-11 by the owner. It refines [D112](D112-administration.md), which gave each user the right to wipe their own account without saying what that does.

## Context

Each user has one encrypted folder holding their apps' data, their settings and their files ([D25](D025-three-folders.md), [D28](D028-verified-os-encrypted-users.md)). The state model describes two operations on an account ([04-state-model.md](../specs/04-state-model.md) section 10):

- **Reset:** the user's apps and settings are deleted and their files are kept. The account stays.
- **Removal:** the user's whole encrypted folder is erased and the account no longer exists.

[D112](D112-administration.md) said each user can wipe their own account. It did not say which of these it meant.

## Options considered

1. Wiping is a reset: files are kept.
2. **Wiping is removal: everything of that account is deleted.** Chosen.
3. Both, as two separate actions the user can pick from.

## Why

The orchestrator asked which was meant. The owner: "remove their own account and delete all associated data, without affecting other accounts (and without affecting wifi/bluetooth)." No further reason was recorded.

## Costs and accepted consequences

- **It cannot be undone on the machine.** The user's files, app data, settings and the local history of all three are inside the folder and go with it.
- **Networks and devices the user added stay.** They are shared by the whole machine ([D35](D035-share-wifi-bluetooth.md)), so wiping an account does not remove them, as the owner stated.
- **Reset still exists as a separate operation** in the state model: removing apps and settings to get back to a clean system with one's files intact is part of the founding idea of the project. Whether and where the desktop offers it is not designed.
- **Not decided:** whether the last administrator may wipe their own account, which would leave the machine with none; and whether wiping does anything to that user's off-machine backups. Both are in Q116.
- Not tested: the removal operation itself has not been run on our image.

## Supersedes and superseded by

Supersedes nothing. Refines [D112](D112-administration.md).

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 10: the exact steps of reset and removal.
