---
id: D461
title: Our own network manager chooses, and systemd-networkd does the plumbing under it
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D472]
refines: [D411]
specs:
  - specs/04-state-model.md
---

# D461: What our own network manager is made of

The network manager that will take NetworkManager's place is ours where it chooses: which network to join, when to use a phone's hotspot, what a sign-in page means, which saved networks a computer has. The part that asks a router for an address and tells the system where to send traffic is systemd-networkd, which is in the image already.

**Status:** decided on 2026-12-28 by the owner, answering task T1901. The design and a trial are done. Nothing is built.

## Context

[D411](D411-networkmanager-now-our-own-later.md) says: NetworkManager now, and a manager of our own beside it. A network manager does two jobs. One is choosing, where all four things that the owner asked for lie: synchronized networks, a hotspot that is joined by itself, smoother hotel Wi-Fi, and networks that an organization sets up. The other is plumbing, which is the same on every computer and which nobody sees.

The choosing is ours in any case. The question was whether we write the plumbing too.

## The owner's answer

> option 1: Use systemd-networkd for the plumbing, and write the choosing ourselves

## Options considered

1. **systemd-networkd for the plumbing** (chosen).
2. **Write both ourselves.** We would control every detail, and the four things would come later.
3. **Do not start yet,** and stay with NetworkManager until after the first release.

## Why

- None of the four things needs a plumbing of our own.
- networkd has met strange routers for years.
- A program that has full control of the network and reads what strangers send is a dangerous place for a mistake. With networkd under it, our program needs no right over the network itself.
- It was tried on our image in a virtual machine, and it holds, with two small additions of ours: one takes out a companion unit's stop command, which kept a networkd that had been killed away for 45 seconds; the other leaves the routes of other programs alone.

## What it costs

- We can do only what networkd can do. How long it waits before it asks a router again cannot be set.
- A program that speaks only the old internet protocol does not work on a network that has only the new one.
- For a time two managers are in the image: this one for the cable first, and NetworkManager for Wi-Fi until ours does everything that it does. One word on the computer says who is in charge, and there is a way back.

## The order

The cable first, on every computer. Then Wi-Fi as it is today, after which NetworkManager may go. Then phone hotspots and the rest of hotel Wi-Fi, then networks of an organization, and synchronized networks once there is a place to keep them.

The plumbing sits behind our own service, so it can still be replaced later without a change above it.

## Links

- [D411](D411-networkmanager-now-our-own-later.md), and who may read which code; [D453](D453-a-small-server-says-whether-a-computer-is-online.md), how a computer knows that it is online
- [specs/04-state-model.md](../specs/04-state-model.md)
