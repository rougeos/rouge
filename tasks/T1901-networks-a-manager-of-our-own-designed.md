---
id: T1901
title: Networks: a manager of our own, designed
status: queued
owner: t-network-notes
area: os
created: 2026-12-27
updated: 2026-12-27T01:45Z
parent: T197
---

## Goal

A network manager of our own, which one day takes NetworkManager's place behind the same service (D411). This task ends with a design; nothing is built in it.

The owner, 2026-12-27: "Let's do networkmanager to unblock, but let's start another track to do our own. We'll want to support things like cloud syncing, auto hotspot connect, more seamless hotel wifi connect, auto enterprise provisioning, and having full control will pay off down the road."

Reading and writing are kept apart. One reader studies NetworkManager's code and writes down, in words of their own, which difficult situations exist and what works in them. Whoever designs and writes ours does not read that code.

## Done when

- [ ] Notes on difficult networks: each situation, how it shows, what works in it, with no code, name or structure of another program
- [ ] What macOS, ChromeOS, Android and Windows do for sign-in pages, hotspots, synchronized networks and networks of an organization
- [ ] A design with its parts, its stages, and the tests that say when it may take NetworkManager's place
- [ ] The choices that are the owner's, few and each with a recommendation
