---
id: T2323
title: External disks: a copy to a slow stick ends when it is on the stick
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T08:23Z
blocked: Waits for a fast external disk to measure the last point with; none is at hand.
parent: T2305
---

## Goal

A copy to a slow USB stick is finished when it says so.

Today a file of 128 MiB "is copied" to a slow stick at once, because the computer keeps it in memory and writes it out later. The eject then takes over a minute, and whoever pulls the stick before that loses the file.

With a limit on how much may wait in memory for one external disk, the copy itself takes as long as the stick needs, its progress bar is true, and the eject is quick. In a trial with a virtual stick (2 MiB a second, a limit of 8 MiB) the copy ended after 63.8 s and the eject took 0.2 s; without the limit the copy ended at 0.0 s and the eject took 64 s.

The kernel has such a limit for each disk. It is one rule for external disks, in the image, and gives no program a new right.

## Done when

- [x] The limit is set for each external disk when it is plugged in, for a card in a reader too, and never for the computer's own disks; shown by a test on an image that is red without the rule
- [ ] A fast external disk is not slowed by it: copies of one large file and of many small ones to a virtual disk of 1 GB a second or more, with and without the limit, differ by 5 % at the most; else the limit follows the disk's speed
- [x] Two copies at once, one to a slow stick and one to a fast disk or to the computer's own, do not slow each other down
- [x] Files is told: its progress bar for a slow stick is true with this, and the wait at the eject is short

## Log

- 2026-12-28T08:45Z started
- 2026-12-28T08:50Z What a limit costs, on virtual sticks (exFAT, 256 MiB files and 2,000 small ones, all of it written out):
  - A disk of 100 or 300 MB a second is not slowed at all by a limit of 8 MiB. The copy just ends when the data is there.
  - A disk of 900 MB a second is: a large file took 1.2 s in place of 0.7 s, and a larger limit did not repair that.
  - So the rule can go by how fast the disk is connected: 8 MiB up to USB 3.0, and no limit above that, where only fast drives are.
  - Still to try: a real copy beside another one, cards, and btrfs, which has a limit of its own for each file system.
- 2026-12-28T10:01Z Built on base/disks-rest-words: no more than 16 MiB wait in memory for one external disk, a card too. Not for a disk with 10 Gb/s and more, and not for Btrfs, which the kernel counts apart
  - 60 MB to a stick of 10 MB a second: the copy took 5.8 s and the eject 0.5 s; without the rule 0.0 s and 6.4 s
  - 16 MiB and not 8: the kernel keeps the limit as a share of the free memory, so it shrinks when that gets scarce. At 300 MB a second 4 MiB still cost nothing, and 2 MiB cost half as much time again
  - A copy to a second disk at the same time was not slowed (1.8 to 2.6 s, alone 1.8 to 2.2 s; without the limit up to 3.8 s)
  - The image test has a case for it, red without the rule in a virtual machine. No disk of 10 Gb/s could be tried
- 2026-12-28T10:07Z At most 450 MB a second, which is what a USB 3.0 disk can do: large files took 1.77 s with 16 MiB and 1.72 s without (3 %), small ones less than without
  - The image test now reads the limit of a card in the computer's own reader too; that part has not run yet
- 2026-12-28T11:27Z In the image: G29 passes (run 52272058346). 60 MB to a stick of 10 MB a second: the copy took 5.8 s, the eject after it 0.5 s, 60 of 60 MB whole
  - A card in a reader is still to be seen in the image. Its row goes with the next run
  - Speed: at most 3 % at 450 MB a second. A disk of 10 Gb/s and more has no limit by the rule; none could be tried
- 2026-12-28T11:29Z checked: Two copies at once, one to a slow stick and one to a fast disk or to the computer's own, do not slow each other down
- 2026-12-28T13:09Z assigned: t2305-disks
- 2026-12-28T14:50Z Nothing open in this task's own code (the 16 MiB limit). It waits for T2305's range on the same branch, whose last check runs now.
- 2026-12-29T00:02Z checked: The limit is set for each external disk when it is plugged in, for a card in a reader too, and never for the computer's own disks; shown by a test on an image that is red without the rule
- 2026-12-29T00:02Z checked: Files is told: its progress bar for a slow stick is true with this, and the wait at the eject is short
- 2026-12-29T00:02Z On main (463cddb27f, full run 52404729987). At most 16 MiB of a copy wait in memory for an external disk, a card too (G29). Files' coordinator is told. Left: that a fast disk is not slowed, for which no disk of that speed was at hand.
- 2026-12-29T01:42Z Nobody works on this now. The last point needs a fast external disk, and none is at hand.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T06:43Z Waits for a fast external disk to measure with. Nobody works on it now.
- 2026-12-29T08:23Z blocked: Waits for a fast external disk to measure the last point with; none is at hand.
