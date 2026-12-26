---
id: T1773
title: Store — Confirm the source of an install when its address changes
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T20:19Z
parent: T1765
---

## Goal

A person chooses an app from one catalog. The configured source then changes address but keeps its name and offers the identical app build. The Store can reject the old selection when either window sees that change (T1768).

What happens if the address changes after the last observation and before the service acts? Install currently carries the app ID, source name and commit. Clarify what the service can guarantee for that choice, including what source the installed copy will follow.

## Done when

- [x] Describe what an install from the original offer does if the source mark changes but the name and commit stay the same. Distinguish this from the existing Changed result for a different build.
- [x] Tell Apps how to keep an install tied to the reviewed source or where the guarantee ends. Start with the existing contract. No change to the current build is requested.

## Log

- 2026-12-26T20:19Z Apps confirmed the service checks the app ID, source name and exact build in halves.rs. Another build gives Changed. If only the source behind that name changes, the same build can still install. Future updates follow the name.
  - Compare the reviewed mark with a fresh List after install and on later changes. A different mark can also mean a key or policy changed. Describe the source as changed unless an address change is known. T1600 covers pausing updates while a change awaits review.
- 2026-12-26T20:19Z checked: Describe what an install from the original offer does if the source mark changes but the name and commit stay the same. Distinguish this from the existing Changed result for a different build.
- 2026-12-26T20:19Z checked: Tell Apps how to keep an install tied to the reviewed source or where the guarantee ends. Start with the existing contract. No change to the current build is requested.
- 2026-12-26T20:19Z done

## Result

Answered. An install is tied to the exact build that was shown: its files and permissions. It is not tied to the address behind the source's name, and the next updates follow the name.

The Store compares the source's mark after the install and later, and tells the person when the source changed. The interface stays as it is.
