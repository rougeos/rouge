---
id: T1773
title: Store — Confirm the source of an install when its address changes
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T20:11Z
parent: T1765
---

## Goal

A person chooses an app from one catalog. The configured source then changes address but keeps its name and offers the identical app build. The Store can reject the old selection when either window sees that change (T1768).

What happens if the address changes after the last observation and before the service acts? Install currently carries the app ID, source name and commit. Clarify what the service can guarantee for that choice, including what source the installed copy will follow.

## Done when

- [ ] Describe what an install from the original offer does if the source mark changes but the name and commit stay the same. Distinguish this from the existing Changed result for a different build.
- [ ] Tell Apps how to keep an install tied to the reviewed source or where the guarantee ends. Start with the existing contract. No change to the current build is requested.
