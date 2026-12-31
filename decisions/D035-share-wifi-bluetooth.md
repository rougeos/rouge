---
id: D35
title: Shared config holds all Wi-Fi networks and all Bluetooth devices
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D110, D411, D421, D462, D465]
specs:
  - specs/04-state-model.md
---

# D35: Shared config holds all Wi-Fi networks and all Bluetooth devices

Every Wi-Fi network any user saves and every Bluetooth device any user pairs goes into the machine's shared config, automatically. There is no share switch and, for now, no exception. With the hostname ([D33](D033-hostname-in-shared-config.md)), that is the whole of shared config. VPNs and everything else stay with the user.

**Status:** decided on 2026-12-10 by the owner. Restrictions may be added later (Q6). How these items are protected on disk was decided on 2026-12-11 ([D110](D110-machine-area.md)).

## Context

[D30](D030-shared-config.md) allowed a small shared store, and as first written it said private was the default and sharing a deliberate act. What exactly goes in it was open (Q51). The owner first said: "let's share all bluetooth control devices + all wifi networks", meaning keyboards, mice and similar input devices; then: "Actually, let's share all bluetooth devices + all wifi networks. We can restrict some more later."

## Options considered

- A share switch per network and per device, private by default.
- Share all Wi-Fi networks and only Bluetooth control devices. Decided first, the same day.
- Share all Wi-Fi networks and all Bluetooth devices. Chosen.

## Why

No reason was recorded for sharing everything rather than control devices only. The owner noted that restrictions can be added later.

## Costs and accepted consequences

From [04-state-model.md](../specs/04-state-model.md) section 3.2:

- Every user can join every saved network, including one saved with a person's own credentials, such as a work network, and connects as that person.
- Every user's session can use every paired device. For a paired phone or computer, that includes its contacts, messages, file transfer and tethering.
- Any user of the machine can, with effort, read every Wi-Fi password and Bluetooth key offline. Settings never shows them, but that is not a cryptographic barrier.

What sharing removes: a Bluetooth keyboard works at the sign-in screen, a network stays connected when the user who added it signs out, and two users no longer pair one device separately and overwrite each other's pairing.

## Supersedes and superseded by

Refines [D30](D030-shared-config.md) and replaces its "private unless a user shares it" reading. It closed open question Q51. Candidate restrictions are listed in Q6. Refined by [D110](D110-machine-area.md): these items sit in one small encrypted area of the machine's own.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 3: contents, costs, and how NetworkManager and BlueZ keep their state in shared config.
