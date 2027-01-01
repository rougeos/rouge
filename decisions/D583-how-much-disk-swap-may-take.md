---
id: D583
title: How much of the disk swap may take
status: decided
date: 2027-01-01
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D571]
specs:
  - specs/22-sleep-and-power.md
  - specs/26-account-service.md
  - specs/32-guarantees-base-system.md
---

# D583: How much of the disk swap may take

Swap files take at most twice the computer's memory, and never more than a quarter of the disk. A small part, a quarter of the memory and between 2 and 8 GB, is kept ready all the time. Swap grows no further when a person has 10 GB or less left free. Below that the system says that disk space is low and what follows from it, in a notification and on the Storage page of Settings.

**Status:** decided on 2027-01-01 by the owner, on task T2865. The part kept ready changes one sentence of [D571](D571-swap-and-hibernation-of-our-own.md), "nothing is set aside"; the rest of D571 stands. Nothing of it is in an image.

## The decision, in the owner's words

The owner chose the first of three options, "At most 16 GB, twice the memory. 212 GB show as free, 198 GB on the fullest day. It stops when 10 GB are left free", and added:

> "We will need to show some sort of low disk space warning when <10GB free that explains some of the consequences (through a notification probably+ a notice in the Storage page of the settings)."

The figures are those of the question's example, a laptop with 8 GB of memory and a disk of 256 GB.

## Context

When memory is full, Rouge pauses the apps and asks which to quit. Swap on the disk lets more apps stay open before that happens. In a trial on a PC held to 8 GB of memory, 144 apps and web pages could be open without it, and 241 were open with it when the trial ended. Each was tried once.

People's encrypted folders take nearly the whole disk from the start, so an installed computer has no room for swap files today. The account service can keep a part free and take it back from the open folders by itself.

## The options

1. **Twice the memory, a small part kept ready** (chosen).
2. **As much as the memory, a small part kept ready.** Less of the disk, and fewer apps stay open.
3. **Twice the memory, nothing kept ready.** 2 GB more show as free in the example. When memory fills very fast, apps may be paused although the disk had room.

## Why

- The space is used only while many apps are open, and comes back about ten minutes after they are closed and at every restart.
- Memory can fill within seconds, and making room can take longer. The part kept ready covers that.
- A person's files come first: swap stops growing before the disk is full.

## What it costs, and what is not known

- The free space that is shown is smaller by the part kept ready, from the first day.
- A nearly full disk keeps fewer apps open, and the person is asked sooner to quit one. That is why the warning has to say so.
- More is written to the disk. How much on an ordinary day is not measured.
- The account service keeping room for swap has been designed, and not yet built or tried.

## Links

- [26-account-service.md](../specs/26-account-service.md), section 10, [32-guarantees-base-system.md](../specs/32-guarantees-base-system.md), section 2.2.3, and [22-sleep-and-power.md](../specs/22-sleep-and-power.md), section 5.
- Board tasks T2865, T2785 and T1781.
