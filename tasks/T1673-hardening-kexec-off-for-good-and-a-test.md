---
id: T1673
title: Hardening: kexec off for good, and a test that devices are held to their own memory
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T17:36Z
parent: T1668
---

## Goal

Two settings that are good for any computer, and that the anti-cheat of large online games also asks for.

- The kernel cannot be replaced by another one while it runs (kexec). Our locked-down kernel refuses it already; one setting says so for good, from the start.
- Devices reach only the memory that is meant for them (IOMMU). On the test PC this is on. No test holds it, so a change could switch it off unseen.

Small. It goes with the next change of the base that is built anyway.

## Done when

- [x] The setting for kexec is in every image, and a test reads it
- [x] A test says whether devices are held to their own memory on a computer that can do it

## Log

- 2026-12-26T14:08Z started
- 2026-12-26T14:08Z The kexec half is in the joint branch: one setting in every image, and test KX1, which also tries to undo it as root. Tried by hand on the test PC: once set, root cannot take it back. It lands with the joint branch's full run.
  - The devices' half needs a setting at start-up that may cost speed, so it is measured on the test PC first. It gets a test in a virtual machine with a memory guard of its own.
- 2026-12-26T14:16Z The devices' half is in the joint branch too: a word on the signed command line, and test DM1 in a virtual machine with a memory guard of its own.
  - Tried on the test PC for one start: every device is held, no complaint of the kernel, the desktop as smooth and the start as fast as without. The smallest disk reads take a little longer, large ones do not.
  - Left: the joint branch's full run, and one look at a computer with an AMD processor when there is one.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T17:36Z checked: The setting for kexec is in every image, and a test reads it
- 2026-12-26T17:36Z checked: A test says whether devices are held to their own memory on a computer that can do it
- 2026-12-26T17:36Z done

## Result

On main. The running kernel cannot be replaced by another (KX1), and every device is held to the memory that its driver gave it (DM1).
