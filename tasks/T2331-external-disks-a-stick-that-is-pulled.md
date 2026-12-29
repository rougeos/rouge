---
id: T2331
title: External disks: a stick that is pulled out keeps its name in the notice
status: done
owner: t2034-external-disks
area: os
created: 2026-12-28
updated: 2026-12-29T00:02Z
parent: T2034
---

## Goal

When a stick is pulled out without an eject, the notice names it: "HOLIDAY was taken out too early".

Sometimes the entry has lost the volume's name, and a person would read of a volume without one. Seen in a virtual machine at 6 of 24 pulls with the service as it is on main, so it is not new. Which of the messages at a pull takes the name away first is not known yet.

## Done when

- [x] What takes the name away is known, from a trial that shows it
- [x] 50 pulls in a row each name the volume; the case is in the image test

## Log

- 2026-12-28T09:33Z The cause for a closed volume: at a pull the partition goes some 40 ms before the disk. In between, the file shows the disk as one volume that cannot be read, without a name, and the notice is made from that
  - Seen at 2 of 10 pulls. With the volume open it did not come up in 34 pulls, though it had before
  - Next: a test that fails on it, then the repair
- 2026-12-28T09:49Z Found and repaired, on base/disks-rest-words. Two things took the name away at a pull:
  - The partition goes a moment before the disk, and the file then showed the bare disk in its place (volume closed: 8 of 12 pulls)
  - The record in which the system keeps the label goes a moment before the disk service's own list does (volume open: 3 of 12)
  - Now what is known of a disk stays for up to two seconds while it goes: 50 of 50 pulls in a row named the volume, half of them with it open
  - The image test has a case that holds the two steps apart. It fails on the old build and passes on the new one in a virtual machine; the run in the cloud follows
- 2026-12-28T09:49Z checked: What takes the name away is known, from a trial that shows it
- 2026-12-28T11:27Z In the image: G29 passes on base/disks-rest-words (run 52272058346), with its case for the lost label
- 2026-12-28T11:29Z checked: 50 pulls in a row each name the volume; the case is in the image test
- 2026-12-29T00:02Z started
- 2026-12-29T00:02Z done

## Result

On main (463cddb27f, full run 52404729987). A stick that is pulled out keeps its name in the notice.
