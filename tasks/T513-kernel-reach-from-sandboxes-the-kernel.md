---
id: T513
title: Kernel reach from sandboxes: the kernel log, modules loaded by a socket, the keyring
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T13:51Z
---

## Goal

The containers trial (T475) read what a sandbox can reach of the kernel on our image, and three things are wider than they need to be.

- The kernel's log can be read by any program (dmesg_restrict is 0), from inside a container too.
- A program in a Flatpak sandbox that opens a socket of a family whose module is not loaded makes the kernel load it: opening a Bluetooth socket loaded the Bluetooth modules.
- A container may use the kernel's keyring calls.

None of them loses data or breaks a boot, so this waits behind the bricks. The work is to decide each with a measurement of what stops working, and to set it in the image with a test.

## Done when

- [ ] dmesg_restrict set to 1 in the image, with what still needs the log named (the updater's reports, the tests) and working
- [ ] Loading a module by opening a socket: which families a sandboxed app and a container may open, set and tested
- [ ] The keyring calls in a container: left or closed, with the reason
