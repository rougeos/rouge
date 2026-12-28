---
id: D411
title: NetworkManager now, hidden behind a service of our own, while a manager of our own is built beside it
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D461]
refines: [D35]
specs:
  - specs/04-state-model.md
---

# D411: Who manages the networks

Rouge ships NetworkManager, hidden behind a small service of ours that the desktop, Settings and the first setup speak to. Beside it a second track starts at once: a network manager of our own, which takes NetworkManager's place when it is good enough.

**Status:** decided on 2026-12-27 by the owner, answering task T197. NetworkManager in the image is built and waits for its full run (T897). The service is not built (T898).

## Context

Nobody can join a Wi-Fi network on our image today. Joining one network (wpa_supplicant) and getting an address are standard programs that stay in any case. The question was the part above them: which network to join, what is saved, networks of a company or school, a phone's hotspot, a hotel's sign-in page.

NetworkManager was first recommended for its VPNs. Since VPNs come as sandboxed apps ([D412](D412-vpn-apps-in-the-sandbox.md)), that reason fell away, and the owner asked whether we get a lot from it or should write our own.

## The owner's answer

The owner chose the first option, "NetworkManager now, hidden behind our own service, so that we can replace it later", and added:

> Let's do networkmanager to unblock, but let's start another track to do our own. We'll want to support things like cloud syncing, auto hotspot connect, more seamless hotel wifi connect, auto enterprise provisioning, and having full control will pay off down the road. Are we allowed to look at the networkmanagaer code to crack the harder situations?

## The options

1. **NetworkManager now, behind our own service** (chosen, with a second track added by the owner).
2. **Write our own now.** The network menu would come later, and networks of companies and schools later still.

An earlier draft also weighed iwd with systemd-networkd, which is smaller and safer with passwords, but has no answer for sign-in pages and for networks of companies and schools.

## Why

- It unblocks the network menu, Settings and the network step of the first setup.
- NetworkManager has years of experience with odd networks that we cannot test here.
- The owner's reason for our own: synchronized networks, joining a hotspot by itself, smoother hotel Wi-Fi and networks set up by an organization all ask for full control.

## May we read NetworkManager's code?

The coordinator's answer, which is not a lawyer's.

- **Reading it is allowed.** Its license, the GPL (version 2 or later), limits copying and changing, not reading. What a program does with a difficult network is a fact, and facts can be written down.
- **Copying is not possible here.** This repository is under the MIT license ([D122](D122-mit-license.md)). A translation into another language, or the same structure under other names, counts as copying.
- **So reading and writing are kept apart,** as for the power modes ([D431](D431-the-power-modes-are-a-service-of-our-own.md)). One reader studies the code and writes down, in words of their own, which situations exist and what works in them. Whoever writes our manager works from those notes, the public standards and trials, and does not read the code.
- wpa_supplicant is under a BSD license, so its code may be read by everyone and even used, with its notice.

## What it costs

- About 4 MB of download for NetworkManager, and one more privileged service of ours to keep safe. It has to exist because NetworkManager uses one right for adding a shared network and for handing out its password.
- The interface must name nothing of NetworkManager's, or the second track cannot take its place without a change above it.
- For a time two pieces of work go on for the same thing.

## Links

- [04-state-model.md](../specs/04-state-model.md), sections 3.3 and 8.3
- [D35](D035-share-wifi-bluetooth.md), networks are the computer's; [D412](D412-vpn-apps-in-the-sandbox.md), VPNs
