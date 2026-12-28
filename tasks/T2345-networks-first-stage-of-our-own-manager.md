---
id: T2345
title: Networks, first stage of our own manager: the cable
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T09:48Z
parent: T1901
---

## Goal

The first stage of our own network manager (D461): the cable, on every computer. NetworkManager keeps Wi-Fi.

The owner on 2026-12-28, answering T1901: "option 1: Use systemd-networkd for the plumbing, and write the choosing ourselves".

For a person: on a network whose switch opens its port late, the computer is online a few seconds after it opens. Two cables, or a dock, are used in a sensible order.

One word on the computer says who is in charge of what, and there is a way back. A computer that can be reached only through its network goes back by itself when nobody confirms the change.

Whoever builds it has not read NetworkManager's code (D411).

## Done when

- [ ] The design stands in specs/ as its own page, with the stages, the tests and what networkd cannot do
- [ ] The tests that the design asks for before this stage pass on an image, on both architectures
- [ ] The way back works after a start without a network, shown by a test
- [ ] Both outside readers have read what runs with a right over the network, and their points are repaired
- [ ] The test PC has run on it, and came back by itself when the change was not confirmed
