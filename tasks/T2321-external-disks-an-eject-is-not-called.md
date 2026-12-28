---
id: T2321
title: External disks: an eject is not called failed for a question that the stick refused
status: in-progress
owner: t2034-external-disks
area: os
created: 2026-12-28
updated: 2026-12-28T10:18Z
parent: T2034
---

## Goal

An eject of a good USB stick does not end as `failed` because some program asked the stick a question that it does not know.

Before it says that a drive can be taken out, the disk service compares the kernel's count of errors for that disk with the one it read when the disk was opened. The kernel counts every command that a disk refuses, not only writes that were lost.

When the firmware updater starts, it asks every disk who it is, in the language of SATA drives. A USB stick refuses that. If a stick is open at that moment, its eject ends as `failed`, and a person reads that not everything may have been written, although nothing is lost.

It starts 15 to 75 minutes after each start of the computer and once a day. Opening the stick and ejecting it again settles it.

It never errs the other way: a drive is not called ejected when something is missing.

## Done when

- [ ] It is known which programs of the image send a disk commands of their own while it is open, and how often: the firmware updater, the disk service under ours, udev's own when all devices are gone through again
- [ ] With each of them running while a stick is open for writing, its eject ends `done`; shown by a test that is red before the repair
- [ ] An eject that did lose a write still ends `failed`: the tests with a disk that refuses a write stay as they are and stay green
- [ ] Firmware updates of drives inside the computer still work

## Log

- 2026-12-28T10:18Z started
- 2026-12-28T10:18Z Which programs of the image are refused something while a stick is open, counted in a virtual machine: only the firmware updater, when it starts and when all devices are gone through again as at a start
  - Nothing was refused at a restart of udisks or of our service, at a change event for every disk, or for lsblk and blkid
  - What the kernel tells whoever holds the volume and the partition open: together every write that failed, on all five file systems, but not a flush that failed for another program. And the service may not hold a person's volume
  - Next: the service sets a higher count aside only when it is certain that nothing was being written while it rose. Tried first against a disk that fails at random
