---
id: D412
title: VPN apps such as Tailscale run as sandboxed apps, through an interface of the system
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D455, D466]
refines: [D184]
specs:
  - specs/00-vision.md
  - specs/03-app-model.md
  - specs/04-state-model.md
---

# D412: VPN apps such as Tailscale run as sandboxed apps, through an interface of the system

Tailscale and other VPNs work on Rouge as ordinary Flatpak apps. They reach the network through a special interface of the system, in the manner of iOS. No program of theirs is installed outside the sandbox.

**Status:** decided on 2026-12-23 by the owner, as part of the vision. How the interface works is open ([Q401](../specs/open-questions.md)); nothing is built.

## The decision, in the owner's words

> "For the vision: VPNs like tailscale and others will need to work as flatpaks with some sort of special interface, like VPNs on iOS. Is there anything like that in the linux world? We need a solution since we don't want programs installed outside the sandbox outside of ours."

## The context

A VPN program for Linux usually has a service that runs as root: it makes a tunnel interface, and changes routes, name servers and firewall rules. Rouge's image is read-only and has no package manager, so such a service cannot be installed, and the owner does not want it to be.

What exists, read on 2026-12-23:

- **Flatpak's portals have no VPN interface**, and a search of that project's reports found no request for one.
- **NetworkManager, reached from the sandbox.** Mozilla's VPN is on Flathub this way: its package may talk to NetworkManager on the system bus. That permission is for all of NetworkManager and not only for a tunnel of the app's own. [Flatpak's permissions on Rouge](D184-flatpak-block-everything.md) start from everything closed.
- **Tailscale has no Flatpak.** A request for one has been open since 2023. It has a mode without a tunnel, in which it acts as a proxy that each program must be told to use.
- **Android has the interface that Linux lacks.** An app describes the tunnel it wants, with its addresses, routes and name servers. The system asks the person, makes the tunnel and hands the app a file descriptor to read and write its packets. The app needs no other right. One VPN runs at a time, the status bar shows it, and the person can block all traffic outside it. Tailscale's Android app, which is open source, works this way.

## Added on 2026-12-26: no VPN of the system's own

Asked which network software Rouge ships, the owner wrote:

> "To be clear, we won't support root/system VPNs anyway, since they'll have to be shipped as a flatpak and work through flatpak-compatible APIs."

So a VPN is always a sandboxed app. The system has no VPN of its own to set up, WireGuard included, and the network software is not chosen for its VPNs.

## Options considered, and why

The owner stated this as a requirement. The reason given is that no programs but the system's own are to be installed outside the sandbox. The ways to meet it have not been put to the owner yet.

## What it costs

These are the coordinator's observations.

- The interface is ours to design and keep, until there is a common one for Linux.
- A vendor's Linux program expects to do as root what the system would do here, so each needs a change. Those with an Android app already have the other form.
- A VPN sees all the traffic given to it. Which apps may ask, and what the person is told, matter as much as the mechanism.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- The app model: [specs/03-app-model.md](../specs/03-app-model.md).
- Open design: tracker Q401.
