---
id: T308
title: Start-up: a hung check of the EFI partition stops the start
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T07:11Z
---

## Goal

A check of the EFI partition that hangs must not stop the start.

Found while measuring T270's cleaner (2026-12-21, aarch64 VM, main's TEST image with the partition's check replaced by a program that never ends): no login after 300 s, on main's image as it is, with or without the cleaner.

Why: two of systemd's own units, the boot loader's update and its random seed, run before sysinit.target and read the partition, which mounts it and runs its check; the check's unit has no time limit.

What is wanted: a bound, so that a machine whose EFI partition cannot be checked still reaches a login with /boot absent, and says so. Candidates: a time limit on the check's unit (the EFI partition is the only one checked that way here), or on the mount, or on the two units.

## Done when

- [ ] A start with the partition's check made to hang reaches login within a stated time, on both architectures, as an integrity test
- [ ] The start's time on a healthy disk is unchanged (S1's figures)
