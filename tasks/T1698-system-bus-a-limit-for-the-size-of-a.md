---
id: T1698
title: System bus: a limit for the size of a message
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T14:58Z
---

## Goal

The system bus takes messages no larger than any program needs, as each person's session bus does since T1538.

The limit is one line in the bus's settings. What the largest honest message is has to be measured first.

## Done when

- [ ] The largest messages of a start-up, a sign-in, an update and a Bluetooth search are measured
- [ ] The limit is set with room above them, and a test holds it
- [ ] Nothing that uses the system bus fails in a full run
