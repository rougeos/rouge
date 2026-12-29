---
id: D472
title: Only the first network adds further routes and name endings
status: decided
date: 2026-12-28
decided_by: lead coordinator
supersedes: []
superseded_by: []
refined_by: []
refines: [D461]
specs:
  - specs/42-networks.md
---

# D472: Only the first network adds further routes and name endings

From stage 2 of our own network manager, only the first network adds further routes and endings of names. Every other link gets its gateway only. Stage 1 stays as today.

**Status:** decided on 2026-12-28 by the lead coordinator, not by the owner. Not built.

## Context

A network gives a computer its address and gateway. It may also give further routes, and endings of names with the server that answers for them. The present manager takes these from every link, as far as its manual says, and the settings of stage 1 do the same. A computer is often on two networks at once, such as a cable and Wi-Fi, and what one gives then counts for the whole computer. "The first network" is the link that the computer uses first when it has several: the cable before Wi-Fi, and Wi-Fi before a phone.

## Options considered

- **As today:** every link adds what it gives.
- **From no network:** every link gets its gateway only.
- **From the first network only:** the link that comes first in the order of use adds its routes and name endings; the others get a gateway.

## Why

From the first network only: an office or home network that is in use keeps what it needs, such as a second subnet behind another router or short names for its own computers, and a further link adds no more than a way out.

From no network would take those from the network in use as well.

Not at once, because stage 1 is no different from today and our manager is switched off in every image. The narrowing needs the program to know which link comes first and to write the links' files again when that changes; stage 2 has that knowledge.

## Consequences

About a day of work and its tests. Some set-ups with two office networks at a time lose the routes and name endings of the second. A VPN's own rules come before all of this.

**A gate:** our manager is not switched on by default in any image before this is in and tested.

## Relationship to earlier decisions

Narrows what the design of [D461](D461-networkd-for-the-plumbing-our-own-choosing.md) lets a network set.

## Specification

See [How it steers networkd](../specs/42-networks.md#22-how-it-steers-networkd).
