---
id: T1917
title: Kernel: the virtual Wi-Fi radio only in the test images
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T02:29Z
parent: T898
---

## Goal

The kernel's virtual Wi-Fi radio (`mac80211_hwsim`) is only in the test images, as the module that hangs a sleep on purpose already is.

The base's kernel settings build it, and nothing of ours takes it out, so the image for people very likely carries it too. It is of use to tests only, and only root can load it.

It goes with the next change of the kernel, because a change of that element rebuilds the kernel. T898's and T897's tests need it to stay in the test images.

## Done when

- [ ] The module is in the kernel element's part for tests, and the test images still load it
- [ ] A check on the product images says that it is not there
