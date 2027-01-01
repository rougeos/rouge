---
id: D571
title: Swap and hibernation of our own, in encrypted files on the main partition
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D583]
refines: [D165, D426]
specs:
  - specs/04-state-model.md
  - specs/22-sleep-and-power.md
---

# D571: Swap and hibernation of our own

Rouge gets swap on the disk and hibernation of its own making, in the way macOS has them. Memory is compressed first. What does not fit goes to swap files on the main partition, made as they are needed. When the computer hibernates, its memory is saved to a file there too. Both are encrypted, and nothing is set aside.

**Status:** decided on 2026-12-30 by the owner, on task T2670. How much of the disk swap may take, and a small part kept ready for it, are decided in [D583](D583-how-much-disk-swap-may-take.md). It is the direction. Trials in virtual machines have begun (T2713, T2785), and nothing of it is in an image.

## The decision, in the owner's words

> "Could we implement hibernation ourselves, without relying on the partial work?"

> "Ok. Let's try to make it happen then, we can do it!!"

> "Go for custom system implementation then, matching macOS. You can do some testing in VM of course."

## Context

Swap on the disk and hibernation were both wanted (D165). The room for them was a partition made at installation, as large as the memory (D426), because no safe way was known to encrypt a swap file on Linux. Hibernation waited for one of two series of changes to Linux, neither of them accepted by its project.

The owner asked why the room has to be set aside at all, what happens when a computer gets more memory, and why laptops with 8 GB of memory and macOS stay usable. A first trial of our own hibernation had worked in a virtual machine.

## The options

1. **Our own, in files on the main partition** (chosen).
2. **The partition for both.** It works with what Linux has today. The room is taken every day, its size is chosen once, and a full computer may not fit its memory into it beside the swap.
3. **The partition for swap, and a file only for hibernation.** The coordinator had recommended this before the owner's last questions.
4. **Carrying one of the two public series for hibernation, or waiting for one.** Both are larger than our trial's change, and neither has a date.

## Why

- Nothing is set aside, and a computer that gets more memory just makes more files.
- The owner expects swap on a fast disk to matter in everyday use with many idle apps. It has not been measured here yet (T2780): the measurements so far were of one program that fills the memory at once.
- Hibernation then depends on no one else's timetable.

## What it costs, and what is not known

- We carry changes to Linux in two sensitive places, and bring them along with each new version. Both outside readers read them before they enter an image.
- Whether files on our file system hold up when memory and disk are both full has to be shown.
- A virtual machine says nothing about devices that do not come back after hibernation. Real computers come after it, and the first laptop with Apple's processor is a question of its own.
- Until files are built and measured, an installation goes on making the partition of D426. How a computer that has one moves over is part of the design.

## Links

- [04-state-model.md](../specs/04-state-model.md) and [22-sleep-and-power.md](../specs/22-sleep-and-power.md), section 5.
- Board tasks T2670, T2713, T2785, T2780 and T086.
