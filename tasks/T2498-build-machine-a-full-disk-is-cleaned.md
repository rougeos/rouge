---
id: T2498
title: Build machine: a full disk is cleaned when no run can start
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-29
updated: 2026-12-29T00:20Z
parent: T456
---

## Goal

The remote tool cleans a slot only as a run starts, and no run starts with less free disk than its floor. So once the disk is below that, nothing can start and nothing cleans.

It happened on 2026-12-29: leftovers of ended runs filled the slots, and two trials stood still until the coordinator removed two folders by hand.

## Done when

- [ ] A run that is refused for the disk has the tool clean first, when no run is up: what a run may remove by the tool's own bounds, and the largest leftovers after that until there is room, each named in the answer
- [ ] Nothing outside the tool's own folders and slots is touched, and nothing while a run is up; tried on a copy of the folders with a stand-in for the free disk
- [ ] kit/docs/remote.md says it

## Log

- 2026-12-29T00:11Z started
- 2026-12-29T00:18Z Written on kit/t2498-full-disk: a start that finds the disk short cleans first, when no run is up; starts come one at a time, so none begins under a cleaning.
  - The check runs the tool's own script on a copy of the machine's folders, with stand-ins for docker and the free disk: 12 tests pass. Faults are being put in one at a time.
- 2026-12-29T00:20Z reworded the goal; it was:
  - The remote tool cleans a slot only as a run starts, and no run starts with less than 15 GB free. So once the disk is below that, nothing can start and nothing cleans.
  - It happened on 2026-12-29: 13 GB free, 3 to 4 GB of leftovers in each slot, and two trials stood still until the coordinator removed two folders by hand.
