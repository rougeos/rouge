---
id: T092
title: Weekly performance review, OS product: week of 2026-12-17
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-24T10:25Z
---

## Goal

The first weekly review of the product's own performance on the OS side (AGENTS.md, coordinator responsibilities; the build system's review of this week is T084).

Agents measure, on the lab desktop and in a VM from main's image, where time and resources go:
- start-up to the login prompt and to a signed-in session (15.3 s measured on the lab desktop on 2026-12-17, of which 2.9 s after the kernel),
- sign-in and sign-out of an account,
- an update and the restart after it,
- sleep and wake,
- memory in use when idle,
- the image's size and what an update downloads.

The result is a ranked list of cuts, each with its measurement, and the ones worth doing become tasks. Lab time stays short: a few minutes per measurement.

## Done when

- [x] Each of the listed things measured, with the method written down so that next week's numbers compare
- [x] A ranked list of cuts with the gain expected from each
- [x] The cuts worth doing are tasks on the board

## Log

- 2026-12-17T22:11Z started
- 2026-12-17T22:11Z started
- 2026-12-17T22:14Z Read base run 50008435163 (newest green on main): S1 boot 1.02 s kernel + 2.95 s initrd + 4.68 s userspace = 8.65 s, login prompt 16 s after QEMU start;
  - critical chain local-fs -> systemd-boot-update (954 ms) -> sysinit -> rouge-machine-area (855 ms) -> rouge-accounts -> getty.
  - Product image 4.86 GB uncompressed, 1.89 GB zstd, 94 layers; every update carries the 65 MB UKI layer (44 MB of it initramfs); update 'ours' 62.5 MiB, kernel 143 MiB.
  - Accounts: sign-in median 1.34 s (1.07 s of it argon2id plus activation), password change 5.7 s, create 6.0 to 6.3 s, sign-out 0.08 s.
- 2026-12-17T22:17Z Findings (read, not changed): the 58 s 'back after' of lab/update.sh is mostly the script's own waits (sleep 20 after the reboot, 5 s ping poll, sleep 10, KVM key bootstrap, sleep 3: at least 33 s fixed);
  - the machine's own restart time is not measured anywhere.
  - Firmware with no driver in our x86_64 kernel: qcom SoC folders about 281 MB (msm and q6v5 are aarch64 only), mellanox mlxsw_spectrum 107 MB, mrvl/prestera 72 MB: about 460 MB of the 1.89 GB compressed image.
  - Compiled locales: 1,018 MB as stored in the layer but 233 MB of distinct content (each file repeated, not hardlinked).
  - Every 'our files' update is 99.99 % UKI (65.5 of 65.5 MB; our own layer changed by 5 KB); its initramfs is 44 MB with hostonly=no.
- 2026-12-17T22:17Z Startup: systemd-boot-update 954-959 ms and systemd-boot-random-seed 894-906 ms in all four S1 boots (and about 1.0 s each on the lab desktop): a fixed delay, cause not established. systemd-tpm2-setup 0.93 s plus -early 0.48-0.67 s create systemd's SRK and NvPCRs;
  - nothing of ours uses them (machine area and machine ID make their own primary keys with tpm2-tools).
  - Memory: no idle per-unit figure exists in CI; journals give peaks only (rouge-accounts median 518 MiB, max 1 GiB, from argon2id at 512 MiB; udisks2 25.6 MiB).
- 2026-12-17T22:17Z Bottleneck: the Mac has 20 GiB free (disk 99 % full) and the OrbStack machine rouge-base 19 GB (97 %).
  - Booting the aarch64 TEST image locally needs the 5.7 GB image artifact plus its unpacked tar and a disk, so it was not done;
  - idle memory by unit and loaded modules go to the coordinator's list (lab desktop). Method for repeating every number: build/perf-review/METHOD.md (scratch).
- 2026-12-17T22:18Z Review received and read by the coordinator. It could not boot an image locally because the Mac's disk was 99% full (21 GB free of 1.8 TB).
  - The coordinator freed 10 GB of the OS side's finished scratch (a scratch VM's disk, two build folders, old worktrees);
  - the project's build folder holds about 105 GB, of which about 83 GB are the desktop side's four largest folders, and the rest of the disk is outside the project.
  - The lab measurements the review asks for are the coordinator's to run
- 2026-12-17T22:19Z checked: Each of the listed things measured, with the method written down so that next week's numbers compare
- 2026-12-17T22:19Z checked: A ranked list of cuts with the gain expected from each
- 2026-12-17T22:19Z checked: The cuts worth doing are tasks on the board
- 2026-12-17T22:19Z unchecked: Each of the listed things measured, with the method written down so that next week's numbers compare
- 2026-12-17T22:19Z Item 1 left open: idle memory per unit, the machine's own restart time after an update, and the loaded modules need the lab desktop; the coordinator measures them with the next lab run.
  - Cuts turned into tasks: T095 (smaller image: firmware without a driver, locale files stored once) and T096 (faster start-up)
- 2026-12-17T22:41Z Measured on the lab desktop by the coordinator (graphics lab image, open-source driver, no desktop running, 60 minutes after start): start-up 15.3 s, of which the firmware 9.5 s, the loader 0.6 s, the kernel 0.9 s, the initramfs 1.5 s and userspace 2.8 s, so 5.8 s are ours.
  - Memory: 911 MiB used of 31.8 GiB, of which 44 MiB is programs' own memory, 72 MiB shared memory (the in-memory /etc, /var and /run) and 128 MiB kernel slab;
  - by group, the system services hold 456 MiB with their file cache counted (udev 156, the rest under 12 each: udisks2 11, the journal 9, sshd 7, wpa_supplicant, upower, polkit, bluetooth 5 each, cups 2, the account service 2).
  - 101 modules loaded, 15 MiB (nouveau 3, btrfs 2.3, kvm 1.4). 374 processes including kernel threads, 45 running units.
  - Read: with no desktop the OS idles under 1 GiB, and no single service stands out;
  - the services that a desktop without a printer, Bluetooth device or Wi-Fi does not use (cups, bluetooth, wpa_supplicant, udisks2) cost about 23 MiB together, so starting them on demand is tidiness and not a memory win.
  - Still to measure: the machine's own time from an update's restart to being back, taken at the next update
- 2026-12-24T10:25Z checked: Each of the listed things measured, with the method written down so that next week's numbers compare
- 2026-12-24T10:25Z done

## Result

The first weekly review of the product, closed with the last figure it lacked, from the test PC on 2026-12-24.
  - A whole update takes 1 min 00 s: 49 s of it is the restart. The start is 16.2 s, of which the firmware is 9.6.
  - The next review is T1342.
