---
id: T2966
title: Computer settings opened later can miss their first reading
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T15:12Z
parent: T497
---

## Goal

After a person picks a language and a keyboard, computer setup opens the time zone page. If the time zone was first read there, the page can wait forever. The name page can miss its answer too. This blocks T497 when a page reads its own setting on opening.

Reproduced on desktop 87 with startFakeComputer and an unanswered time zone in force as UTC. Watch computer.name alone until it gets a value, then watch computer.timeZone and computer.timeZones. Once the list arrives, current(computer.timeZone) is still unknown.

In kit/packages/system/src/family.ts, onLine drops an initial answer whose source has no reader yet. Give later readers the current answer while the same helper is running. Leave a time zone that has never been chosen unanswered.

## Done when

- [ ] Watch only the computer name until the first answers arrive, then the time zone. The time zone shows the system answer without a write or restart.
- [ ] A check fails before the repair and passes afterwards. Reading the on-demand list of time zones still starts only when requested.
