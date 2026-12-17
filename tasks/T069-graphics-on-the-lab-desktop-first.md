---
id: T069
title: Graphics on the lab desktop: first accelerated picture from our OS
status: queued
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T06:08Z
---

## Goal

Nothing graphical has run on our OS on real hardware yet: the image boots to a text console. The first step towards a desktop is the graphics stack in the image and proof that it works on the lab desktop: the kernel's display path, Mesa for Intel and AMD, Nvidia's graphics libraries beside its driver (they are not in the image yet), a seat for the session, and one accelerated full-screen test program drawing on the RTX 5080. The desktop session's compositor then has something to run on. Starts when the Nvidia product image (T052) has landed, since both touch Nvidia's files.

## Done when

- [ ] The graphics libraries are in the image: Mesa, and Nvidia's on the Nvidia image
- [ ] An accelerated test program draws on the lab desktop's screen with Nvidia's driver, checked through the KVM
- [ ] The same in a VM without a graphics card (software rendering), as a test in every build
- [ ] What the desktop session's compositor needs from the image is written down and agreed with the kit coordinator
