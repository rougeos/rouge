---
id: T1705
title: Store — Identify the current source before showing a saved index
status: queued
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:16Z
parent: T1697
---

## Goal

T1697 kept obsolete search results out of view by using a simulated source revision. Check what the installed service and Kit already provide. Determine what a fresh Store process can know while offline, after disabling a source or after replacing it with another of the same name.

Use existing code and generated examples only. Check the effect on a search, a selected page, icons and an install. Keep real source changes and the service interface with their owners.

## Done when

- [ ] Trace the source from the service to the Store. Separate durable identity, a new local catalog, the enabled state, a change signal and the current offer. State what survives a restart.
- [ ] Use one small example to show what can change without being detected, or demonstrate that the current fields suffice. Check both before and after a restart and preserve unaffected results.
- [ ] Identify the smallest missing capability if needed and route it through the coordinator. No privileged changes or new data format.
