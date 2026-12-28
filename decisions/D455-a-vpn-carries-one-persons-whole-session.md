---
id: D455
title: A VPN carries the whole session of the person who turned it on, and nobody else's
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D466]
refines: [D412]
specs:
  - specs/00-vision.md
  - specs/03-app-model.md
  - specs/04-state-model.md
---

# D455: A VPN carries the whole session of the person who turned it on, and nobody else's

A person installs a VPN app, such as Tailscale, as a Flatpak. While it is on, everything in their session goes through that network, other apps included. Another person who is signed in at the same computer is not on it.

**Status:** decided on 2026-12-28 by the owner, in the answer to task T2143. The design is written (T1114) and nothing is built. Four details were decided later the same day ([D466](D466-choosing-and-losing-a-vpn.md)): who may offer a VPN, one or several at a time, what happens when the app crashes, and whether devices on the VPN may reach this computer.

## The decision, in the owner's words

> "Also, let's now decide how we're going to support in-flatpak VPNs. I need to be able to install a Tailscale flatpak and, when enabled, connect my whole session to that network, including other apps (but not other users). Like VPNs work in iOS."

## Context

[D412](D412-vpn-apps-in-the-sandbox.md) says that VPNs are sandboxed apps and reach the network through an interface of the system. It left open whose traffic a VPN carries. On most systems it is the whole computer's.

## Options considered

1. **The whole computer**, as a VPN on Linux usually works. Whoever turns one on also decides for everybody else who is signed in.
2. **The person's whole session.** Chosen.
3. **Only programs that are told to use it.** Tailscale offers this without a tunnel, as a proxy. Each program has to be set up for it.

## Why

The owner stated it as a requirement and named iOS as the model.

## How it is meant to work

The app describes the tunnel it wants. A small service of ours makes it and hands the app one file, through which the app reads and writes the traffic. The app gets no right over the network itself. The service sends the traffic of that one person into the tunnel, and keeps the app's own outside it.

This was tried in small, with two people who each had a tunnel, or one of them none.

**Names are part of it.** The first design accepted one limit: the computer has a single place that looks up internet names, so a VPN that answers all names would have answered them for everybody. That does not fit this decision. How names are kept apart too is designed together with the network that each person's apps get ([D454](D454-each-persons-apps-share-a-network-of-their-own.md)).

## What it costs

- A service of ours with the right to change the computer's network. It is read by both outside reviewers before it is merged.
- Tailscale's own Linux program cannot be used unchanged, because it changes the computer's network itself. Its open Android code does what is needed. We would write a small package from it and keep it up to date.
- The system's own traffic, such as updates and the time, does not go through a person's VPN.

## Supersedes and superseded by

Refines [D412](D412-vpn-apps-in-the-sandbox.md): whose traffic a VPN carries.

## Where the detail lives

- [00-vision.md](../specs/00-vision.md)
- [03-app-model.md](../specs/03-app-model.md)
- [04-state-model.md](../specs/04-state-model.md), several people at one computer
