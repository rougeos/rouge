---
id: T914
title: Copy: on a slow disk, a count that does not stand still
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T17:06Z
parent: T847
---

## Goal

A copy counts what reached the disk, in steps of 16 MiB (T847). The slower the disk, the longer the count stands still between two steps: up to 1.6 s was measured at 20 MB/s on exFAT, and at 5 MB/s it should be several seconds.

Files takes its speed over the last two seconds (T911). On such a stick it would show 0 and then a jump, again and again, while the copy is going well.

The way to try: let the step follow the speed of the disk. It is as much as the disk writes in about 0.2 s, at least 1 MiB and at most the 16 MiB that a fast disk needs (T847: smaller steps cost 6 to 10% on btrfs with text, and nothing at 20 MB/s).

It comes on top of T847, which lands as it is (kit coordinator, 2026-12-23).

## Done when

- [ ] Measured at 5 and at 20 MB/s, on exFAT and on ext4, and on fast btrfs and ext4: the time against a plain copy, the longest time the count stands still, and when each count arrives
- [ ] On a disk that is writing at 5 MB/s or more, the count never stands still for more than about half a second, and the copy takes at most about 5% longer than a plain one
- [ ] Apps have the series of counts, to replay in the checks of the speed meter of Files
- [ ] README, changes.md and the checks say how the count moves on a slow disk

## Log

- 2026-12-23T16:33Z The measurement is written and its run goes: 51383030678, on kit/t914-measure at 86928861b, a branch that is not to land.
  - Ways: a plain copy, steps of 16 MiB, and steps that follow the disk (what it wrote in the last 0.2 s, 1 to 16 MiB).
  - Disks: exFAT and ext4 at 20 and at 5 MB/s, fast btrfs and ext4. Read for each: the time, the longest time the count stands still, and when each count came.
  - From a dry run against a pretend disk with a queue without end: there the count never stood still, not even with 16 MiB steps. So the pauses should come from the disk's queue being full while a step is handed over. The run prints the size of that queue.
- 2026-12-23T17:06Z Read hosted run 51383030678. Its unit part failed through my measurement and not through the code: a wait for the system's device list hung, and the step's four minutes ran out. The step's log was kept, so what came before that can be read.
  - Fast disks: steps that follow the speed cost the same as steps of 16 MiB. btrfs 16% faster than plain, btrfs with text 5% slower, ext4 7% faster.
  - exFAT at 20 MB/s: the count stood still for up to 1.58 s with 16 MiB, 0.76 s with steps by speed. Better, and over the aim of half a second.
  - Not measured: 5 MB/s, and ext4 on a slow disk.
  - Why 0.76 s: that disk ends newer writes before older ones. Then the count catches up in one go, the speed looks too high, and the next step comes out too large.
  - A small simulation of such a disk gives 1.61 s and 0.90 s for the two, close to what was measured.
  - The remedy: take the slower of two speeds, the last step's and the whole copy's. In the simulation no disk from 5 to 400 MB/s then stands still for more than 0.4 s.
  - A second measurement goes, with that rule, and with a disk that has the queue of a USB stick.
