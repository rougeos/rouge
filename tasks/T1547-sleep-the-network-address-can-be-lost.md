---
id: T1547
title: Sleep: the network address can be lost after several sleeps in a row
status: queued
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-25T10:21Z
parent: T090
---

## Goal

After several sleeps close together, a computer may be left without its network address until someone reconnects it.

Seen on 2026-12-25 in an ARM virtual machine during the sleep rules' tests, not on a computer:
- when the next sleep came 0.3 to 2 seconds after a wake, the wired link had lost its IPv4 address within about a dozen sleeps, and did not get it back in over a minute;
- with about 7 seconds between sleeps, 16 of 16 kept it;
- telling the network service to configure the link again brings it back.

A person opening and closing a laptop's lid quickly could do the same. Which network software we ship is not decided (T197), so the first step is to know whether the fault is the network service's own or ours.

## Done when

- [ ] The cause is known, from the network service's log and its source: ours, or the project's own
- [ ] Tried on the test PC, a few minutes: does a real card do it
- [ ] Tried with the other network software (T897)
- [ ] Repaired, or on the list in os/docs/upstream.md, with a test if it is ours
