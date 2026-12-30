---
id: T2657
title: Accounts: a person's folder turned read-only on a completely full disk, though its room was set aside
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T14:39Z
parent: T178
---

## Goal

When the disk is full, a person's folder goes on working in the room that is set aside for it.

In main's run of 29 December (52582834591, accounts short-5, test S-C) that did not hold once. The test had filled the disk to its end as the system itself, the disk's own records too. Then the person's folder was filled. The disk refused a write into room that counted as set aside, and the folder's file system turned read-only.

Nothing was lost in silence: every file was there afterwards, and the sign-out said that data may be lost.

It is rare: the same test passed in the full run of image 29 before it. A folder that turned read-only on 27 December had another cause, a shrink that was ended half way (T178); that repair holds.

## Done when

- [x] What refused the write is known, shown with the kernel's own lines, and how often it happens
- [x] It is known whether a person can get there in daily use, or only the test, which fills the disk as the system itself
- [x] Repaired with a test that fails without the repair, or a proposal with its cost is with the coordinator

## Log

- 2026-12-29T21:27Z Started: reading the run, the kernel's source and the earlier repeats' tools.
- 2026-12-29T21:30Z Read in the kernel's source of our pin: a write into a NOCOW file's set-aside space still asks the outer file system for bookkeeping room (A5 of spec 26). Trial of it on a hosted runner with the run's image.
- 2026-12-29T21:46Z On a hosted runner, the image of the run: with the outer disk's bookkeeping full, a plain 4 KiB write into a set-aside NOCOW file is refused with no room (kernel needs 384 KiB free there, 368 KiB were left). Seven repeat jobs started, with and without T2494.
- 2026-12-29T22:34Z The sharp case (leave less than one write's room of bookkeeping on the disk, then fill the folder): the folder turned read-only in 15 of 15 rounds, on images with and without T2494. The counting jobs ran over their time limit and are started again, printing as they go.
- 2026-12-29T23:21Z Cause shown: a write into set-aside room still needs 384 KiB free in the disk's own records, and the test fills them to the end. The step as it stands, repeated: 0 failures in 376 rounds (200 with T2494, 175 without, 1 more). The sharpened case: 18 of 18 failures on both. No small repair; a proposal with its cost is with the coordinator.
- 2026-12-29T23:21Z checked: What refused the write is known, shown with the kernel's own lines, and how often it happens
- 2026-12-29T23:21Z checked: Repaired with a test that fails without the repair, or a proposal with its cost is with the coordinator
- 2026-12-29T23:23Z The cause is shown: a write into a folder's set-aside space also needs room for the partition's own bookkeeping, and the disk had none left.
  - The step as it is written did not fail in 376 further rounds; a sharper form fails every time.
  - The coordinator's decision: a small reserve for that bookkeeping, which the account service gives up in time (128 MiB of disk), and the test waits for that pass. It is built after image 31 closes.
- 2026-12-29T23:45Z Correction: this is the fault that T2629 repairs already, with the room it keeps for the disk's own bookkeeping. So no second reserve is built.
  - The sharper form of the test runs now on the image that has T2629. If it passes there, this task closes with image 31.
- 2026-12-29T23:59Z The sharper test (settled files, exact sizes, five rounds) passes on the image with T2629's reserve: hosted run 52639541550, no failure. This task closes when image 31 is on main.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z assigned: os-coordinator
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z checked: It is known whether a person can get there in daily use, or only the test, which fills the disk as the system itself
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). A folder no longer turns read-only on a completely full disk; the reserve of T2629 is the repair.
