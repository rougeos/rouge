---
id: T195
title: A smaller initramfs: only what finds the disk
status: queued
owner: initramfs agent
area: os
created: 2026-12-18
updated: 2026-12-18T13:45Z
---

## Goal

From T096 (spec 24 section 12.11). The initramfs is 44.2 MB inside the signed kernel image, about twice the kernel, and most of it is not about finding the disk: network and Wi-Fi drivers with their firmware, file systems we do not boot from, LVM, RAID and LUKS, FIDO2 and PKCS#11, the hardware database, keymaps. Settled by the OS coordinator on 2026-12-18: cut those, and keep every driver for a disk or its controller that dracut puts in today (MMC, SD, card readers, USB storage and Intel VMD included), because the image is one for all machines and a machine whose disk is not found does not start at all. Expected: about 20 MB less in every kernel update.

## Done when

- [ ] The initramfs holds only what finds the disk and switches to it, with every disk and controller driver of today kept; its size before and after, per part
- [ ] The image build fails if a driver for the test VM's or the lab desktop's disk is missing from the initramfs
- [ ] Boots in the VM tests on both architectures' images and, before landing, on the lab desktop
- [ ] Start-up measured before and after; what is given up (a root on LVM, RAID or LUKS, a prompt in the initramfs, network boot) written in spec 24

## Log

- 2026-12-18T13:45Z assigned: initramfs agent
