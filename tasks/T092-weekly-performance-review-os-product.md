---
id: T092
title: Weekly performance review, OS product: week of 2026-12-17
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T22:14Z
---

## Goal

The first weekly review of the product's own performance on the OS side (AGENTS.md, coordinator responsibilities; the build system's review of this week is T084). Agents measure, on the lab desktop and in a VM from main's image, where time and resources go: start-up to the login prompt and to a signed-in session (15.3 s measured on the lab desktop on 2026-12-17, of which 2.9 s after the kernel), sign-in and sign-out of an account, an update and the restart after it, sleep and wake, memory in use when idle, the image's size and what an update downloads. The result is a ranked list of cuts, each with its measurement, and the ones worth doing become tasks. Lab time stays short: a few minutes per measurement.

## Done when

- [ ] Each of the listed things measured, with the method written down so that next week's numbers compare
- [ ] A ranked list of cuts with the gain expected from each
- [ ] The cuts worth doing are tasks on the board

## Log

- 2026-12-17T22:11Z started
- 2026-12-17T22:11Z started
- 2026-12-17T22:14Z Read base run 50008435163 (newest green on main): S1 boot 1.02 s kernel + 2.95 s initrd + 4.68 s userspace = 8.65 s, login prompt 16 s after QEMU start; critical chain local-fs -> systemd-boot-update (954 ms) -> sysinit -> rouge-machine-area (855 ms) -> rouge-accounts -> getty. Product image 4.86 GB uncompressed, 1.89 GB zstd, 94 layers; every update carries the 65 MB UKI layer (44 MB of it initramfs); update 'ours' 62.5 MiB, kernel 143 MiB. Accounts: sign-in median 1.34 s (1.07 s of it argon2id plus activation), password change 5.7 s, create 6.0 to 6.3 s, sign-out 0.08 s.
