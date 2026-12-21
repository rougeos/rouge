---
id: T354
title: Account service: three older faults of the space manager
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T15:07Z
---

## Goal

Three faults in the account service's space manager that are older than the update-room work, found by its outside readings (2026-12-21). None loses data; each can refuse or delay something wrongly.

## Done when

- [ ] A folder that is busy during a rebalance is left out of the plan of shares, not counted as an empty participant (today another folder can be shrunk by gigabytes for nothing and grown back at the next tick)
- [ ] The service's request read has a time limit, and a failure to set the run folder's mode stops the start instead of being ignored
- [ ] A sign-in's minimum is judged on the folder's real free space once mounted, not on the superblock's estimate, which reads higher (a folder can open with less than the minimum)
