---
id: T1114
title: VPN apps in the sandbox: an interface of the system, as on iOS and Android
status: queued
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T23:37Z
---

## Goal

Tailscale and other VPNs work on Rouge as sandboxed apps, and nothing of theirs is installed outside the sandbox (D412).

The owner, 2026-12-23: "For the vision: VPNs like tailscale and others will need to work as flatpaks with some sort of special interface, like VPNs on iOS. Is there anything like that in the linux world? We need a solution since we don't want programs installed outside the sandbox outside of ours."

Linux has no such interface for sandboxed apps today. Android's is the nearest model: the app says which tunnel it wants, the system asks the person, makes it, and hands the app one file to read and write its packets.

It starts after the network software is chosen (T197, Q400) and the network service stands (T898), since the tunnel, its routes and its name servers are made there.

## Done when

- [ ] A short design accepted by the coordinator: how an app declares and asks, who makes the tunnel, routes and name servers, how the app's own traffic stays out of its tunnel, several signed-in people, always on, and blocking what is outside
- [ ] The owner's answers to Q401's choices are recorded
- [ ] Tailscale tried on the test image through the interface, with no right beyond it, and measured for speed
- [ ] An app that did not get the person's yes gets no tunnel, and the person can end one from the menu bar
