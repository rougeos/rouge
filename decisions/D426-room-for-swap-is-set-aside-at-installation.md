---
id: D426
title: Room for swap is set aside when Rouge is installed, as large as the computer's memory
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D571]
refines: [D101, D165]
specs:
  - specs/04-state-model.md
  - specs/22-sleep-and-power.md
---

# D426: Room for swap on the disk

An installation makes a partition for swap, last on the disk. It is as large as the computer's memory, at least 8 GB and at most 32 GB. A disk under 128 GB gets none.

**Status:** decided on 2026-12-26 by the owner, answering task T086 with the first of three options, as recommended. Swap itself is not switched on yet.

## Context

Rouge will have swap on disk and hibernation ([D165](D165-disk-swap-and-hibernation.md)). Where they go has to be chosen when the system is installed, and is hard to change later. A person does not see that space as free.

A file on our file system was looked at first. It cannot be encrypted safely: writing memory out would need the file system, which itself needs memory at that moment.

## The options

1. As much as the computer's memory, between 8 and 32 GB, and nothing on disks under 128 GB. Chosen.
2. Half the memory, at most 16 GB. Hibernation would often not fit.
3. Nothing: compressed memory only, as today, and no hibernation.

## Why

The owner took the recommended option and gave no further reason. The reason given with it was that it leaves room for hibernation, which the owner had asked for.

## Costs and consequences accepted

- On a 256 GB disk, a computer with 16 GB of memory gives up 16 GB.
- The partition is made and stays unused until swap on disk is ready. In a trial the computer could still stop answering for some seconds when its memory was full, and that has to be solved first.
- What is written there will be encrypted with a new key at each start that is never stored. Hibernation will need a key of another kind, which is still open (Q115).
- Linux cannot hibernate with Secure Boot on yet. This decision only keeps the room for it.
- A computer installed before this keeps compressed memory only, unless it is installed again.

## Links

- [D101](D101-disk-layout.md), [D165](D165-disk-swap-and-hibernation.md)
- Tasks T086, T1520, T1558 and T1559
