---
id: D465
title: Whoever saved a network may forget it, and an administrator any
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D35, D462]
specs:
  - specs/42-networks.md
  - specs/04-state-model.md
---

# D465: Who may forget a Wi-Fi network

The computer remembers who saved a Wi-Fi network. That person can make the computer forget it. An administrator can forget any network, and is warned when it is another person's. Everybody else needs an administrator's password for it.

The same holds for Bluetooth devices and whoever paired them.

**Status:** decided on 2026-12-28 by the owner, in the answer to the Bluetooth menu's questions (task T2224). Being built (T2344, T2252).

## Context

Saved networks and paired devices belong to the whole computer ([D35](D035-share-wifi-bluetooth.md)). A few minutes earlier on the same day the owner had said that only administrators forget a network ([D462](D462-who-forgets-a-network-and-whose-wifi-switch.md)). Then came the same question for Bluetooth: may somebody who is not an administrator forget a device that others use too?

## The owner's answer

> We should remember who paired the device. Admins can remove any device (with a warning if it's another user's), while normal users can only remove their devices, or need an admin password to do it anyway. Let's actually do the same thing for wifi networks.

## The options

For Bluetooth the desktop's coordinator had offered two: anybody may, and is told that others lose the device too; or only an administrator may. The owner chose a third. Nobody is stuck with a mistake of their own, and nobody can take away what somebody else set up.

## Details that are the coordinator's

- A network belongs to the person who saved it first. Whoever joins it later uses it, and it does not become theirs.
- Where it is not known who saved a network, it counts as another person's. That is so for one from the setup of the computer, and for one of a person whose account was removed.
- Settings says "yours" or "another person's", and not whose. A list of names would tell everybody who was where.
- The administrator's password is asked by the desktop's own question, as for a restart with others signed in ([D422](D422-a-restart-with-someone-else-signed-in.md)). That question is not built yet (T878). Until it is, Settings says that an administrator can do it.
- Leaving a network, and joining it by itself or not, stay open to anybody at the screen.

## What it costs

- The computer keeps a note of who saved which network. The note stays on the computer and goes with the network.
- A network that somebody saved long ago can be forgotten by them although others rely on it. They are told that it is gone for everybody.

## Links

- [specs/42-networks.md](../specs/42-networks.md), [specs/04-state-model.md](../specs/04-state-model.md), section 3
- Tasks T2344 (Wi-Fi), T2252 (Bluetooth), T878 (the administrator's question)
