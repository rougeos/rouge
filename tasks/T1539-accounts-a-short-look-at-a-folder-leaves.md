---
id: T1539
title: Accounts: a short look at a folder leaves no read error in the log
status: done
owner: t1521-joint
area: os
created: 2026-12-25
updated: 2026-12-26T17:36Z
parent: T1482
---

## Goal

When the account service looks at a folder for a moment and lets it go again, the system's device scanner may still be reading it. The kernel then writes a read error to its log.

Nothing is damaged: the read is the scanner's, not ours, and it is refused because the device is gone. But a read error in the log looks like a failing disk, and a power-cut test (GB4) went red over it on 2026-12-25 with every file whole.

The scanner leaves a device alone while its user holds a lock on it. The service takes that lock while it sets a folder's device up.

## Done when

- [x] The device of a folder is locked from its making until it is set up or let go, and not longer: the scanner still sees a folder that stays open
- [x] GB4 passes in a full run, and the kernel's log of the accounts tests has no read error of a loop device

## Log

- 2026-12-25T09:27Z The red is on GB4 in run 51753638440. An earlier run of main (51744577684) shows the same quick making and remaking of the device without the read error, so this is older than that branch.
- 2026-12-25T09:30Z The account service locks a folder's loop device from before it is bound until the volume is open. A new root test holds that; 50 openings take the same time with and without. The I/O error itself could not be made to come on the build machine.
- 2026-12-25T09:42Z Committed on base/joint-1, not pushed. All 64 root tests and the account service's unit tests pass on the build machine.
- 2026-12-25T09:43Z Read and accepted (f2405b7a4, on the shared branch): the folder's device is locked from its making until the folder is open.
  - The read error could not be brought about on purpose, so the test checks the lock itself.
  - It goes with the shared branch, and both outside readers get it with the rest.
- 2026-12-26T17:36Z checked: The device of a folder is locked from its making until it is set up or let go, and not longer: the scanner still sees a folder that stays open
- 2026-12-26T17:36Z checked: GB4 passes in a full run, and the kernel's log of the accounts tests has no read error of a loop device
- 2026-12-26T17:36Z done

## Result

On main. The folder's device is locked from its making until the folder is open; GB4 passes in the full run.
