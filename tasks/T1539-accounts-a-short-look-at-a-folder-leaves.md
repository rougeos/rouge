---
id: T1539
title: Accounts: a short look at a folder leaves no read error in the log
status: queued
owner: t1521-joint
area: os
created: 2026-12-25
updated: 2026-12-25T09:27Z
parent: T1482
---

## Goal

When the account service looks at a folder for a moment and lets it go again, the system's device scanner may still be reading it. The kernel then writes a read error to its log.

Nothing is damaged: the read is the scanner's, not ours, and it is refused because the device is gone. But a read error in the log looks like a failing disk, and a power-cut test (GB4) went red over it on 2026-12-25 with every file whole.

The scanner leaves a device alone while its user holds a lock on it. The service takes that lock while it sets a folder's device up.

## Done when

- [ ] The device of a folder is locked from its making until it is set up or let go, and not longer: the scanner still sees a folder that stays open
- [ ] GB4 passes in a full run, and the kernel's log of the accounts tests has no read error of a loop device

## Log

- 2026-12-25T09:27Z The red is on GB4 in run 51753638440. An earlier run of main (51744577684) shows the same quick making and remaking of the device without the read error, so this is older than that branch.
