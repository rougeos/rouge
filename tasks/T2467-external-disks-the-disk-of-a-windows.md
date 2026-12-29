---
id: T2467
title: External disks: the disk of a Windows computer that is hibernated is opened for reading only
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T19:09Z
parent: T2305
---

## Goal

Found while NTFS sticks were repaired (T2459), on 2026-12-28.

When Windows hibernates, it keeps what it knows of its disks in a file and goes on with that when it wakes. Somebody who takes such a disk out, saves something on it here and puts it back can lose files: Windows does not see the change and writes over it.

Fast Startup, which is on by default, is a hibernation too, so a computer that was "shut down" can be in this state.

Today we open such a volume for writing. The kernel's driver looks at whether the volume was left dirty, and not at the hibernation file. Other systems do look at it.

Tried with a file that begins as a hibernation file does, in a virtual machine. Not known: whether a real one is marked dirty as well, which would already make it read-only here. No Windows is run for this task.

## Done when

- [x] A volume with a hibernated Windows on it, or one that Windows left with Fast Startup, is opened read-only, and the disk's state says why, with a word that Files and Settings can show
- [x] Nothing is written to such a volume before that is known, not by the opening either
- [x] A row on an image has a volume with a hibernation file that is in use and one with an old, empty one: the first is read-only, the second opens as any other; seen red without the rule

## Log

- 2026-12-28T20:34Z The lead coordinator, 2026-12-28 20:34Z: this comes before the other work on disks, since it keeps people from losing files.
- 2026-12-28T20:35Z assigned: t2305-disks
- 2026-12-28T20:36Z started
- 2026-12-28T20:48Z The rule is written, on a work branch: before an NTFS volume is opened, the service reads from the volume itself whether a Windows sleeps on it. Nothing is opened for that, so nothing can be written by it.
  - If one sleeps, every NTFS volume of that disk is opened only to be read, and the disk's state says hibernated. If it cannot be told, it is opened only to be read too, and says not_clean as before. An empty or used-up file does not count.
  - Tested in the build machine: 115 tests of the service, and the look alone on volumes that ntfsprogs and the kernel's driver made, also with 20,000 files in the top folder. Still to come: the new part of G29 on our image, and the time on a slow stick.
- 2026-12-28T20:53Z Waiting since 20:33Z for room for a test machine: another one has all the memory that test machines may use together. The new part of G29 and the time on a slow stick need it. The change itself is ready to be read.
- 2026-12-28T20:55Z Written, tested and read: before an NTFS volume is opened, the service looks whether a Windows sleeps on it, and then opens it only to be read, with the word hibernated. For the twenty-third joint branch; its test on an image comes there.
- 2026-12-28T20:55Z The change is read and approved, and pushed with the one before it; both land with the twenty-third. Still to come: the new part of G29 on our image, and the time on a slow stick, also of one that is made to be slow.
- 2026-12-28T21:12Z Tried on our image in a virtual machine, with the new part of G29.
  - With the service of the image: the disk of a Windows that sleeps is opened for writing and changed, so the test is red on exactly the four values that say so.
  - With the new service: opened only to be read, the word `hibernated`, files can be read and copied, a save is refused, and not a byte of the volume has changed. Every value is as wanted, also for an ordinary NTFS disk.
- 2026-12-28T21:14Z checked: A volume with a hibernated Windows on it, or one that Windows left with Fast Startup, is opened read-only, and the disk's state says why, with a word that Files and Settings can show
- 2026-12-28T21:14Z checked: Nothing is written to such a volume before that is known, not by the opening either
- 2026-12-28T21:17Z Measured on a slow stick (20 MB a second): the look adds nothing that can be noticed on an ordinary one, 0.3 s with 5,000 files in the top folder and 1.3 s with 20,000.
  - While one stick took 13.7 s to open, another was opened and ejected in under 0.2 s each.
  - Left: G29 with its new part on a runner, and one line of the README to be read.
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-28T22:59Z On main since 22:48Z is the desktop's half alone: its reader knows the disk of a Windows that sleeps.
  - The base's half, which looks at the disk and opens it only to be read, is on base/ntfs-asleep and planned for the twenty-third joint branch, after two outside readings.
- 2026-12-29T00:02Z The look for a sleeping Windows: review points repaired, read and approved. It goes into the twenty-third joint branch.
- 2026-12-29T00:07Z The test PC has no Windows on its disk, so how a real one leaves its sleep file is still to be read on another computer. Until then a disk that cannot be judged is opened only to be read.
- 2026-12-29T01:47Z It is in the twenty-third joint branch, whose second full run is under way (52427324947). Nobody works on it until that is read.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T05:03Z The work is done and in the twenty-third joint branch, whose full run is 52448023589. The coordinator reads it and lands it.
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589. The points still open above stay open.
- 2026-12-29T19:09Z checked: A row on an image has a volume with a hibernation file that is in use and one with an old, empty one: the first is read-only, the second opens as any other; seen red without the rule
- 2026-12-29T19:09Z Closed: shown by row G29 with a stick that holds a sleeping system, and with one whose file is used up. No real Windows was used.
- 2026-12-29T19:09Z done
