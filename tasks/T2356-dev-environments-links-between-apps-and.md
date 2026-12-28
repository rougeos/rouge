---
id: T2356
title: Dev environments: links between apps and environments, and the commands of a linked app
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T10:04Z
parent: T826
---

## Goal

The commands of a linked app run inside its environment, never on the computer (D432, D457).

It waits for dev mode's switch, the environments and the service that answers for host commands.

## Done when

- [ ] A linked app's command runs in the environment; every other caller is refused
- [ ] Taking a link away closes what is open
- [ ] A link follows a rename and a restart
