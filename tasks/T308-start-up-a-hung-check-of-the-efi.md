---
id: T308
title: Start-up: a hung check of the EFI partition stops the start
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T12:39Z
---

## Goal

A check of the EFI partition that hangs must not stop the start.

Found while measuring T270's cleaner (2026-12-21, aarch64 VM, main's TEST image with the partition's check replaced by a program that never ends): no login after 300 s, on main's image as it is, with or without the cleaner.

Why: two of systemd's own units, the boot loader's update and its random seed, run before sysinit.target and read the partition, which mounts it and runs its check; the check's unit has no time limit.

What is wanted: a bound, so that a machine whose EFI partition cannot be checked still reaches a login with /boot absent, and says so. Candidates: a time limit on the check's unit (the EFI partition is the only one checked that way here), or on the mount, or on the two units.

## Done when

- [ ] A start with the partition's check made to hang reaches login within a stated time, on both architectures, as an integrity test
- [ ] The start's time on a healthy disk is unchanged (S1's figures)

## Log

- 2026-12-21T12:11Z started
- 2026-12-21T12:25Z VM: aarch64 TEST disk from main's green run 50781808702 (download 511 s, seal and install 228 s) in my own folder under build/esp-check
- 2026-12-21T12:39Z Seen to fail on main's image: the ESP's check made to hang through an SMBIOS credential (systemd.unit-dropin.systemd-fsck@.service, ExecStart=sleep infinity): no login in 300 s
  - console: the check, the boot loader update and the random seed waiting, no limit
  - Trial A1 (TimeoutStartSec=30s on the check only): login at 56 s, userspace 64.5 s
  - every reader of /boot (bootctl x2, then logind, then ls) re-runs the check and waits 30 s more
  - Trial A1b (30 s, StartLimitBurst=1, a critical journal line): login at 55 s, userspace 35.6 s
  - one 30 s wait; logind and later readers get ENODEV at once (start-limit-hit); /boot stays an automount that cannot mount
  - bootc status with /boot absent: rc 0 in 0.2 s, full output
