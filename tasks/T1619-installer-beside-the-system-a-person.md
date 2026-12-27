---
id: T1619
title: Installer: beside the system a person already has
status: in-progress
owner: t1876-into
area: os
created: 2026-12-26
updated: 2026-12-27T19:37Z
parent: T1558
---

## Goal

A person installs the system beside the one they have, and keeps both.

The owner in T1558, 2026-12-26, about the first version erasing the whole disk: "Ok, but I think we'll quickly need to support partitioning. Especially on mac where people will pretty much need to install side by side."

On a PC it means: make room beside Windows without losing anything, even when its disk is encrypted; a place for our boot files beside Windows' own; and start-up keys that let both systems start.

On a Mac the place is made from macOS, and the engine takes the partitions it is given. That part is the Mac area's.

It follows the first installer (T1559, T1561), and what is built there must not stand in its way.

## Done when

- [ ] A design on one page: how room is made beside Windows, encrypted or not, what can go wrong at each step, and what is checked before anything is written
- [ ] The engine installs into partitions it is given, on a disk that holds another system, and a test shows that nothing of the other system changed
- [ ] Both systems start after it, with protection at start-up on
- [ ] The Mac's installation uses the same engine

## Log

- 2026-12-26T11:48Z The Mac area has read the first installer's engine: nothing in it stands in the way. For installing into given partitions it will need:
  - disks with 4096-byte sectors, which it refuses today;
  - partitions taken by what they are and not by their number, with checks on those partitions only and the rest of the disk left as it is;
  - more than one start-up partition on the disk, and one that already holds files that must stay;
  - a computer whose own secret comes from another part than a security chip of a PC;
  - a swap partition that is already there.
- 2026-12-27T05:21Z From T1876: a boot image that another system put directly into EFI/Linux stays there beside ours and would show in our start menu. To be decided with this task: hide it, or show it with that system's name.
- 2026-12-27T06:44Z From T1876: after an installation into given partitions, the start-up partition's fallback loader is ours. A computer that loses its firmware's list of what to start may then start our system instead of the other one, so the page for people should say how to pick the other system again.
- 2026-12-27T19:30Z assigned: t1876-into
- 2026-12-27T19:30Z The page starts now: the engine that writes into given partitions is on main (T1876), so what is missing is how the room is made and what a person has to do first. The page comes to the coordinator, then its choices to the owner. Nothing is built before.
- 2026-12-27T19:31Z started
- 2026-12-27T19:37Z The sources for the page are read: Microsoft's documents on encryption, shrinking and start-up partitions, the UEFI and chip specifications, the boot loader's and the updater's source.
  - One finding changes the plan: Windows does not support two start-up partitions on one disk, and the updater already knows a separate partition for the boot images beside a small shared one.
  - Next: small trials with made-up disks.
