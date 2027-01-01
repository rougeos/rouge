---
id: T2321
title: External disks: an eject is not called failed for a question that the stick refused
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T07:03Z
parent: T2034
---

## Goal

An eject of a good USB stick does not end as `failed` because some program asked the stick a question that it does not know.

Before it says that a drive can be taken out, the disk service compares the kernel's count of errors for that disk with the one it read when the disk was opened. The kernel counts every command that a disk refuses, not only writes that were lost.

When the firmware updater starts, it asks every disk who it is, in the language of SATA drives. A USB stick refuses that. If a stick is open at that moment, its eject ends as `failed`, and a person reads that not everything may have been written, although nothing is lost.

It starts 15 to 75 minutes after each start of the computer and once a day. Opening the stick and ejecting it again settles it.

It never errs the other way: a drive is not called ejected when something is missing.

## Done when

- [x] It is known which programs of the image send a disk commands of their own while it is open, and how often: the firmware updater, the disk service under ours, udev's own when all devices are gone through again
- [x] With each of them asking while a stick is open and nothing is being written, its eject ends `done`; shown by a test that is red before the repair (a question in the middle of a writing, or on a disk with a write cache, still ends as `failed`: the two cannot be told apart safely)
- [x] An eject that did lose a write still ends `failed`: the tests with a disk that refuses a write stay as they are and stay green
- [ ] Firmware updates of drives inside the computer still work

## Log

- 2026-12-28T10:18Z started
- 2026-12-28T10:18Z Which programs of the image are refused something while a stick is open, counted in a virtual machine: only the firmware updater, when it starts and when all devices are gone through again as at a start
  - Nothing was refused at a restart of udisks or of our service, at a change event for every disk, or for lsblk and blkid
  - What the kernel tells whoever holds the volume and the partition open: together every write that failed, on all five file systems, but not a flush that failed for another program. And the service may not hold a person's volume
  - Next: the service sets a higher count aside only when it is certain that nothing was being written while it rose. Tried first against a disk that fails at random
- 2026-12-28T10:59Z Two causes seen in a virtual machine, and repaired on a branch:
  - A program asks the disk something that it does not know, as the firmware updater does when it starts. What a disk counts while nothing is being written to it is now left out. Each line of that rule has a test that is red without it
  - A hard disk in a USB case, without partitions: the system asks it for its name again in the middle of each eject, so that eject always ended as failed. A rule now gives it the names that it had when it was plugged in. No disk is called anything else for it
  - Next: rounds on five file systems with a disk that fails at random, where a wrong word must not come up once, then the image test
- 2026-12-28T11:09Z Rounds with a disk that fails at random, the real service, FAT, 40 rounds:
  - 6 rounds with a real failure: all 6 ended as failed, none as done
  - 34 rounds without one: 14 ended as done, 20 as failed though nothing was lost. In 16 of these 20 there was writing and questions at the same time, which the rule cannot tell apart and does not try to
  - 4 of the 20 had no writing. Likely the question came before the first flush or in the last second before the eject. The next rounds note the times, to know it
  - The other four file systems wait for a machine
- 2026-12-28T11:30Z On base/disks-refused (e7692a8cd), its run is 52285736142. It has G29's new cases: a question that the disk does not know, the firmware updater's start, the same on a disk that did lose a write, and a hard disk in a USB case without partitions. None of the four has run on an image before
  - The run also reads the limit of a card in a reader (T2323)
  - The other four file systems' rounds wait for a machine, 30 minutes at the most
- 2026-12-28T12:47Z The rule is pushed on base/disks-refused; its image test, run 52285736142, was still going at 12:48 UTC.
  - Left: reading that run, and the long rounds on exFAT, NTFS, ext4 and Btrfs
- 2026-12-28T13:07Z Run 52285736142: one row of G29 was red, and the cause is the test. It is repaired locally (not pushed)
  - The case of a disk that lost a write read the disk's count after the copy. With no more than 16 MiB waiting in memory (T2323) the disk refuses the write during the copy already
  - Shown in a virtual machine, 3 rounds each: with the limit the six errors come during the copy, without it at the flush. The eject ended as failed each time, as it has to
  - The other new cases passed on the image: the question that a disk does not know, the firmware updater's start, and the hard disk in a USB case without partitions
- 2026-12-28T13:09Z assigned: t2305-disks
- 2026-12-28T13:20Z The change (T2321's rule and the repairs of T2305) is read by the coordinator and with its readers. It stays as it is until they have ended
  - Waiting in the queue of the build machine: the last check of one repair taken out, clippy, and the build for the rounds on exFAT, NTFS, ext4 and Btrfs
- 2026-12-28T15:00Z The repair is on the external disks' branch (T2305) and lands with it, in the joint landing after the twentieth. Nothing else is open here.
- 2026-12-28T15:20Z The rounds with a real service and a disk that fails at random, on the new code: 32 each on exFAT, ntfs3, ext4 and Btrfs, and 20 more on ext4. 23 had a refused request. Wherever a write was refused, the eject ended as failed. In two the only refused request was a flush sent when the disk was switched off, after everything was on it: those ended done, rightly.
- 2026-12-28T15:22Z To the two rounds with a refused flush: in the second one the kind and the time of the request were recorded, and the files compared in a trial of its own were whole. The first had one refused request too, of a kind that was not recorded; it is judged by the second.
- 2026-12-28T17:02Z Still going: this repair is part of T2305's range, whose agent is running the last tests. It lands with it, after the twentieth joint branch.
- 2026-12-28T17:56Z The records are one word for each disk now (base/disks-refused, not pushed). In one range with T2305, at the coordinator.
- 2026-12-28T18:27Z One more case is covered: a disk is not called safe when something else was opened on it during an opening that failed. In T2305's range, at the coordinator.
- 2026-12-28T20:07Z Written and in the twenty-second joint branch's tree. Its image run (52367461543) is under way; its rows close the open points.
- 2026-12-28T21:47Z The external disks' test is green by hand on a real image with the repair (integrity run 52385946786, G29); it lands with the twenty-second joint version.
- 2026-12-28T23:27Z Built and tested on an image (G29). It is in the twenty-second joint branch, whose second full run is going (52404729987), and is on main when that lands.
- 2026-12-29T00:02Z checked: An eject that did lose a write still ends `failed`: the tests with a disk that refuses a write stay as they are and stay green
- 2026-12-29T00:02Z On main (463cddb27f, full run 52404729987). A question that a disk refuses no longer makes an eject a failed one, and a lost write still does (G29). Left: which programs ask, and firmware updates inside the computer.
- 2026-12-29T01:42Z Nobody works on this now. Next, after the disks' branch (T2305) is pushed: which programs ask a stick that question.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T06:43Z Waits its turn: nobody works on it now. The disks' branch it comes after (T2305) is in the twenty-fourth image, whose check of external disks passes.
- 2026-12-29T08:23Z started
- 2026-12-29T08:32Z A question that comes right after the volume was opened, or right before an eject, still ended it as failed: no look on one side of it. A look at each of those two moments ends that, by the same rule; unit tests red without each, green with them (branch base/eject-refused, local)
- 2026-12-29T09:03Z Committed a633c44497 on base/eject-refused (local). In a virtual machine, before and after: a question right after the opening or right before the eject ended 10 of 10 ejects as failed, now none; a lost write ends as failed in 6 of 6, both before and after. A disk with a memory of its own, or a question while something is being written, still ends as failed: nothing the kernel tells without a new right separates those safely
- 2026-12-29T09:04Z checked: It is known which programs of the image send a disk commands of their own while it is open, and how often: the firmware updater, the disk service under ours, udev's own when all devices are gone through again
- 2026-12-29T09:04Z checked: With each of them asking while a stick is open and nothing is being written, its eject ends `done`; shown by a test that is red before the repair (a question in the middle of a writing, or on a disk with a write cache, still ends as `failed`: the two cannot be told apart safely)
- 2026-12-29T09:04Z Repaired, read by the coordinator, for image 26. The service now also looks at the disk's count when an opening ends and when an eject begins.
  - On a virtual machine, a question right after the opening or right before the eject ended the eject as failed 5 times of 5 before, and 0 of 5 now. A lost write still ends as failed, 3 of 3.
  - Decided by the coordinator: where a question and a lost write cannot be told apart, it stays failed. That is on a disk with a write cache, and in the middle of a writing. Ejecting it again settles it.
  - Left: the disks' test on image 26, and that firmware updates of drives inside the computer still work.
- 2026-12-31T07:03Z Test PC, image 34: the firmware updater lists the built-in NVMe drive, as one that can be updated, with no error in its journal. No firmware was written: a real update of a drive was not tried.
