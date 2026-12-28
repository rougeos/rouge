---
id: D158
title: No access to another user's data
status: decided
date: 2026-12-16
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D464]
specs:
  - specs/26-account-service.md
  - specs/04-state-model.md
---

# D158: No access to another user's data

One account on a machine never reads or writes another account's files. There is no shared folder between accounts and no way to grant another account access to one's files.

**Status:** decided on 2026-12-16 by the owner, in these words: "I don't think we'll allow cross user data access at all." The wording is the owner's; it is recorded as the rule until the owner changes it.

## Context

A machine can have several accounts, each with its own encrypted folder ([D28](D028-verified-os-encrypted-users.md)). What accounts share was left to be decided; the owner had said early on that the existing solutions for shared data were not satisfying. So far the only things shared are machine settings such as Wi-Fi networks and Bluetooth devices ([D35](D035-share-wifi-bluetooth.md)), and nothing of the users' own.

The rule was stated in answer to a narrower question (tracker item Q155). At sign-out the account service must close a folder and remove its key from memory. A process of another account can hold a copy of the folder's mounts and so keep it from closing. The service was built to remove the key within a bounded time anyway, at the price, in the worst case, of the last writes; the owner was asked whether that order was right. The answer was the rule above.

## Options considered

None were laid out: the owner stated the rule directly. What it rules out is any form of sharing between accounts' folders (a shared folder, or permissions and access lists granted to another account).

## Why

The owner gave no reason beyond the statement. None is added here.

## What follows (the orchestrator's reading)

- **It is already how the folders are built.** The top of each folder is owned by root, with access for that user only, and the user cannot change it ([26-account-service.md](../specs/26-account-service.md) section 3). Another account cannot enter it, whatever the owner of the files does to their own files' permissions.
- **Holding a folder is not access.** A process of another account that kept a copy of the mounts can keep the folder from closing, but cannot read or write in it. The case the Q155 question feared, another account writing into a folder throughout its sign-out, needs write access that no other account has.
- **The sign-out stays as built:** the key leaves memory in bounded time even when the folder is held (section 6.6), now as a backstop for a case that should not carry data. Nothing in the owner's answer asks to remove it.
- **Machine settings stay shared** ([D30](D030-shared-config.md), [D35](D035-share-wifi-bluetooth.md)): they are not a user's data.
- **To do:** a test that an account cannot list, open or write anything in another account's folder, including after the owner of the files loosens the permissions of their own files or adds an access list; and a check that nothing in the image offers a place that two accounts can both write to and that survives a restart.

## Costs and consequences accepted

- **People who share a machine cannot hand each other files on it.** They need something outside the accounts: a removable disk, a network service, or later a cloud service.
- **An administrator cannot read a user's files either.** Administrators can remove an account or reset the machine ([D112](D112-administration.md)), not open a folder. *Changed on 2026-12-28 by [D464](D464-an-administrator-can-give-a-new-password.md): they can set a new password for somebody who is not an administrator, unless that person turned on advanced protection.*

## Links

- [26-account-service.md](../specs/26-account-service.md): folder layout and permissions (section 3), sign-out (section 6.6).
- [D28](D028-verified-os-encrypted-users.md): the OS is verified and each user's data is encrypted.
