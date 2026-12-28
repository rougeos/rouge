---
id: T2323
title: External disks: a copy to a slow stick ends when it is on the stick
status: in-progress
owner: t2034-external-disks
area: os
created: 2026-12-28
updated: 2026-12-28T08:50Z
parent: T2305
---

## Goal

A copy to a slow USB stick is finished when it says so.

Today a file of 128 MiB "is copied" to a slow stick at once, because the computer keeps it in memory and writes it out later. The eject then takes over a minute, and whoever pulls the stick before that loses the file.

With a limit on how much may wait in memory for one external disk, the copy itself takes as long as the stick needs, its progress bar is true, and the eject is quick. In a trial with a virtual stick (2 MiB a second, a limit of 8 MiB) the copy ended after 63.8 s and the eject took 0.2 s; without the limit the copy ended at 0.0 s and the eject took 64 s.

The kernel has such a limit for each disk. It is one rule for external disks, in the image, and gives no program a new right.

## Done when

- [ ] The limit is set for each external disk when it is plugged in, for a card in a reader too, and never for the computer's own disks; shown by a test on an image that is red without the rule
- [ ] A fast external disk is not slowed by it: copies of one large file and of many small ones to a virtual disk of 1 GB a second or more, with and without the limit, differ by 5 % at the most; else the limit follows the disk's speed
- [ ] Two copies at once, one to a slow stick and one to a fast disk or to the computer's own, do not slow each other down
- [ ] Files is told: its progress bar for a slow stick is true with this, and the wait at the eject is short

## Log

- 2026-12-28T08:45Z started
- 2026-12-28T08:50Z What a limit costs, on virtual sticks (exFAT, 256 MiB files and 2,000 small ones, all of it written out):
  - A disk of 100 or 300 MB a second is not slowed at all by a limit of 8 MiB. The copy just ends when the data is there.
  - A disk of 900 MB a second is: a large file took 1.2 s in place of 0.7 s, and a larger limit did not repair that.
  - So the rule can go by how fast the disk is connected: 8 MiB up to USB 3.0, and no limit above that, where only fast drives are.
  - Still to try: a real copy beside another one, cards, and btrfs, which has a limit of its own for each file system.
