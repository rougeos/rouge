---
id: D22
title: Multi-user, with no machine-wide shared settings
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D30]
specs:
  - specs/04-state-model.md
  - specs/00-vision.md
---

# D22: Multi-user, with no machine-wide shared settings

The system supports several users on one machine. The direction set with it was that there are no machine-wide shared settings: Wi-Fi and similar state belong to a user and are unavailable until that user signs in.

**Status:** decided on 2026-12-10 by the owner. Refined the same day by [D30](D030-shared-config.md): multi-user stands, but a small shared config store is allowed for what cannot sensibly belong to one user.

## Context

The founding brief puts all mutable files in the home folder: user files and app files, so that removing config and apps leaves the system "100% clean as new", with "no small files littered all over the place". It did not say whether one machine has one user or several (Q2).

On most Linux systems, a lot of state is machine-wide: saved Wi-Fi networks, Bluetooth pairings, the hostname, printers, and whatever services write under `/etc` and `/var`. The owner answered Q2: "multi-user, but we need some decisions around shared data. I don't like current solutions. Could we maybe do without wifi and anything like that until a user is signed in?"

## Options considered

- Single user.
- Multi-user with machine-wide settings, as on most Linux systems.
- Multi-user with every setting belonging to a user, active only while that user is signed in.

## Why

The owner does not like how current systems handle shared data. Keeping every setting with a user follows the founding brief's rule that mutable state lives in users' folders and nowhere else.

## Costs and accepted consequences

The state-model work that followed showed what strictly per-user state costs:

- No network before someone signs in, so no OS updates or time sync before sign-in.
- A Bluetooth keyboard cannot type at the sign-in screen, because its pairing belongs to a user who has not signed in yet.
- Two users cannot share one Bluetooth device: a device keeps one key per computer, so a second user pairing it overwrites the first user's pairing.
- macOS keeps such state at machine level too, and its own sign-in screen only reconnects many third-party Bluetooth devices after login.

These led directly to [D30](D030-shared-config.md).

## Supersedes and superseded by

Refined by [D30](D030-shared-config.md), whose contents were then set by [D33](D033-hostname-in-shared-config.md) and [D35](D035-share-wifi-bluetooth.md). It closed open question Q2. Related decisions on the same subject: per-user encryption ([D28](D028-verified-os-encrypted-users.md)) and the three folders in each user's home ([D25](D025-three-folders.md)).

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md): the state model, including what the machine holds (section 1.2), shared config (section 3) and the multi-user mechanics (section 6).
