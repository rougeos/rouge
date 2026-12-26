---
id: T1668
title: Games: what large online games need from the system, and what a game mode is
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T13:33Z
---

## Goal

People who play games should be able to use this system, big online games with anti-cheat included.

Owner, 2026-12-26, as the branding coordinator relays it: "Omarchy managed to get Fortnite running. Let's see what we can do so that we can also appeal to gamers. Our DE will probably have a dedicated game mode to allocate as much resource as possible to the running game."

This is a reading first, nothing is built. It asks what such games need from a system, what we have already (a verified start, a security chip, a signed kernel), and what goes against our own rules.

The hard point is known: an anti-cheat that wants a service of its own on the system, outside a sandbox, meets the rule that only the system's own programs run there (D413). That would be the owner's question.

The game mode itself was named by the owner with D182; its tuning side is T274.

## Done when

- [ ] A page says, with sources, what the anti-cheat programs of the large online games ask of a Linux system, and which of it we have
- [ ] It says how a store for games and its games run in a sandbox today, and what is missing on ours
- [ ] It says what a game mode would do, from what other systems do and what we measured
- [ ] The questions that are the owner's are listed in plain words, each with a recommendation

## Log

- 2026-12-26T13:28Z reworded the goal; it was:
  - People who play games should be able to use this system, big online games with anti-cheat included.
  - Owner, 2026-12-26, as the branding coordinator relays it: "Omarchy managed to get Fortnite running. Let's see what we can do so that we can also appeal to gamers. Our DE will probably have a dedicated game mode to allocate as much resource as possible to the running game."
  - This is a reading first, nothing is built. It asks what such games need from a system, what we have already (a verified start, a security chip, a signed kernel), and what goes against our own rules.
  - The hard point is known: an anti-cheat that wants a service of its own on the system, outside a sandbox, meets the rule that only the system's own programs run there (D413). That would be the owner's question.
  - The game mode itself is T274 and Q212.
- 2026-12-26T13:28Z started
- 2026-12-26T13:29Z Part 1 (anti-cheat on Linux): Epic's Linux beta of Fortnite and its second Easy Anti-Cheat are public and confirmed by several outlets; its makers' pages refuse automated reading, so requirements come from search summaries and distribution pages. Now on parts 2 and 3.
- 2026-12-26T13:32Z Parts 1 to 3 read: the Linux requirements of Epic's second anti-cheat, the other vendors' positions, and what store packages of game launchers ask for in a sandbox. Now on parts 4 to 6.
- 2026-12-26T13:33Z Study written: all six parts and four questions for the owner. Handed to the area's coordinator.
