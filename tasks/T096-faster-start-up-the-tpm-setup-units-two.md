---
id: T096
title: Faster start-up: the TPM setup units, two units with a fixed second, the initramfs
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T09:10Z
---

## Goal

From the first weekly performance review (T092). Start-up after the kernel takes 2.9 s on the lab desktop and 4.7 s in the test VM. Found: systemd-tpm2-setup and its early part take about 1.25 s on the lab desktop to create a TPM key that nothing of ours uses (the machine area and the machine ID make their own); systemd-boot-update and systemd-boot-random-seed each take about 1.0 s on every start, on every machine, which looks like a fixed delay and not work; switching from the initramfs takes 1.7 s. Also from the review, to decide and not to cut blindly: a smaller initramfs holding only what is needed to find the disk (about 25 to 30 MB less in every update, since the signed kernel image is most of an update), and what the image starts or ships that a desktop does not use (the printing stack, about 180 MB, is a product question for the owner; podman-remote, 40 MB).

## Done when

- [ ] The cause of the fixed second in the two boot units found, and removed or moved after login
- [ ] The TPM setup units checked against the boot integrity design (spec 21, Q131) and turned off if nothing needs them
- [ ] A decision on the initramfs's contents, with the risk stated
- [ ] Start-up measured before and after on the lab desktop and in the VM test

## Log

- 2026-12-18T09:10Z started
