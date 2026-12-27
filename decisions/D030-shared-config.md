---
id: D30
title: A small shared config store for the machine
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D33, D35, D110, D111, D421]
specs:
  - specs/04-state-model.md
---

# D30: A small shared config store for the machine

The machine has a shared config store for the things that cannot sensibly belong to one user, such as Bluetooth pairings and Wi-Fi, and it holds as little as possible. It is an explicit, listed set of items, shown in settings as belonging to the machine, readable before anyone signs in, and wiped by a factory reset. Everything not on the list stays in a user's folder.

**Status:** decided on 2026-12-10 by the owner. It refines [D22](D022-multi-user.md). Its contents were then set by [D33](D033-hostname-in-shared-config.md) and [D35](D035-share-wifi-bluetooth.md). As first written it said that private was the default and sharing a deliberate act; D35 replaced that with automatic sharing. On 2026-12-11 [D110](D110-machine-area.md) set how it is protected, and [D111](D111-account-cards.md) added the account cards beside it.

## Context

[D22](D022-multi-user.md) set the direction that all state belongs to a user. Working it through showed cases that strictly per-user state cannot handle ([04-state-model.md](../specs/04-state-model.md) sections 2 and 3.2):

- A Bluetooth keyboard cannot type at the sign-in screen, because its pairing belongs to a user who has not signed in.
- Two users cannot share one Bluetooth device: a device keeps one key per computer, so the second user's pairing overwrites the first's.
- macOS itself keeps such state at machine level; with FileVault on, some third-party Bluetooth devices reconnect only after login.

The owner, after seeing these: "Ok, let's have some shared config then," and "But let's have as little as possible in shared config."

## Options considered

- Keep everything per user ([D22](D022-multi-user.md)) and accept the cases above.
- A small, explicit shared store for what cannot belong to one user.
- Conventional machine-wide settings, as on most Linux systems.

## Why

The cases above cannot work with strictly per-user state, and the platform the owner compared against handles them at machine level. The owner allowed shared config while keeping the original intent by limiting it to as little as possible.

## Costs and accepted consequences

- The shared store holds secrets (Wi-Fi passwords, Bluetooth keys) on a machine whose OS is not encrypted ([D28](D028-verified-os-encrypted-users.md)), so it needs its own protection. The proposal is one small encrypted area for the machine, opened by the TPM at boot or by any user signing in (Q55).
- What is in it is shared by every user of the machine; which items should later be restricted to one user is Q6.
- To keep the list explicit and testable, only the three system services that own these items write there, and a CI check fails if anything else appears.

## Supersedes and superseded by

Refines [D22](D022-multi-user.md). Refined by [D33](D033-hostname-in-shared-config.md) (the hostname is stored here) and [D35](D035-share-wifi-bluetooth.md) (all Wi-Fi networks and all Bluetooth devices, shared automatically). A cache shared between users was added beside it by [D31](D031-runtime-cache.md) and removed again by [D34](D034-no-shared-cache.md). It closed open question Q47. Refined by [D110](D110-machine-area.md) (shared config sits in one small encrypted area, opened by the TPM or by any user signing in; closed Q55) and [D111](D111-account-cards.md) (each user's account card is kept at machine level, in the same area; closed Q54).

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 3: what shared config holds, what sharing costs, how NetworkManager, BlueZ and the hostname use it, and how it is protected offline.
