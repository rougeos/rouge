---
id: T905
title: Kernel: fast USB storage everywhere, and wired network chips on aarch64
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T16:07Z
parent: T325
---

## Goal

USB drives use the fast protocol (UAS) on every image, and wired network works on aarch64 machines as it does on a PC.

Found on 2026-12-23 while reading the Mac kernel's options (T840): USB_UAS is off in all our kernels, so an external SSD goes through the old, slower protocol. On aarch64 the drivers of two common wired network chips (Broadcom tg3, Aquantia 10 Gb) are off too, which the PC image has.

A kernel option costs a full kernel build on each architecture, so this goes with the next kernel change and does not start one of its own. The Mac variant gets its own in T840.

## Done when

- [ ] USB_UAS is on in the generic kernel on both architectures, and tg3 and Aquantia on aarch64
- [ ] The kernel check names them, so that they cannot go missing again
- [ ] On the lab PC a USB drive is seen using the uas driver, or it is said that no such drive is there to try
