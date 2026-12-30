---
id: T2668
title: File dialogs: an app gets a folder on an external disk, never the whole disk
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T00:33Z
---

## Goal

The owner decided that an app gets no whole external disk, only a folder on it (D456, the third rule). The part of the desktop that hands folders to apps is older than that and still gives the whole one, if the person picks it. Its page says so too. It should follow the decision.

## Done when

- [ ] An app that asks for a folder is not given an external disk as a whole, by the mount itself and not by its path alone; a folder on it is given as before
- [ ] The page on file dialogs says the same, with what a network share or a disk of the computer's own does
- [ ] Files says in the dialog that a folder on the disk has to be chosen, before the person can confirm (Apps)

## Log

- 2026-12-30T00:18Z started
- 2026-12-30T00:20Z Apps looked at the dialog in the product: it gives files alone today, and no external disk is in it. So no app can get a whole disk now; the rule is repaired before folders are offered. The words in the dialog come with the folder design (T2669).
- 2026-12-30T00:33Z Repair pushed to kit/t2668-whole-disk: the top of an external disk is told by its mount (statx and the kernel's list of mounts) and by its path; unit tests with real mounts in a namespace. Running: hosted jobs on both processors, and the mounts test in a build machine.
