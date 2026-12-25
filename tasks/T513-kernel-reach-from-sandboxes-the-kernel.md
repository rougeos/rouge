---
id: T513
title: Kernel reach from sandboxes: the kernel log, modules loaded by a socket, the keyring
status: in-progress
owner: t513-reach
area: os
created: 2026-12-22
updated: 2026-12-25T05:25Z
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

## Log

- 2026-12-25T05:00Z assigned: t513-reach
- 2026-12-25T05:00Z started
- 2026-12-25T05:00Z Started: reading what reads the kernel log, what Flatpak and Podman let a program open, and what our kernels build as modules (from main's published dev image).
- 2026-12-25T05:10Z Kernel log: nothing of ours reads it without root (journald, the test scripts, the lab tools all run as root). Chosen: kernel.dmesg_restrict=1; an administrator uses journalctl -k or sudo dmesg.
- 2026-12-25T05:10Z Modules: chosen a modprobe.d file of ours that turns off the socket-loaded families and protocols nothing uses, and a udev rule that loads Bluetooth's protocols with an adapter. No patch to Flatpak or Podman. Checked with the image's own modprobe (dry run, aarch64).
- 2026-12-25T05:10Z Keyring: recommended to leave as Podman's default has it (specs/37). Measured on an OrbStack kernel only; to be repeated on our image in a VM.
- 2026-12-25T05:10Z Committed on base/kernel-reach (not pushed), with tests KR1, F22, CT10 and BT1. Not run yet: waiting for the coordinator's reading and a VM slot.
- 2026-12-25T05:11Z Read and accepted as written.
  - The kernel's log is for root's programs. An administrator reads it with journalctl -k or sudo dmesg.
  - Opening a socket no longer loads modules that nothing in the image uses. A Bluetooth adapter brings its own.
  - The keyring calls in containers stay as Podman has them: each container has its own keyrings, and closing one more call would mean keeping our own copy of Podman's whole list.
  - Next: a trial in a VM, then one full run. It needs no outside reading, because it adds no program.
- 2026-12-25T05:11Z Commits read and accepted by the coordinator. Taking the VM (aarch64, 4 GiB) for before and after on main's image.
- 2026-12-25T05:25Z VM, before and after (aarch64, main's image): without the files a container as its root reads the log and the request list loads its modules; with them nothing is loaded from the host, a container or an app, and the log is refused. A wheel member still reads journalctl -k. No new failed unit or journal warning at start.
- 2026-12-25T05:25Z Bluetooth with virtual adapters: the three protocol modules are loaded before bluetooth.service starts (3 of 3). Without the udev rule BlueZ logs that BNEP is missing. Podman's published port and own network, and vsock loopback, work before and after.
- 2026-12-25T05:25Z Found beside: genl on this image aborts when it prints a family (iproute2 7.3.0, with or without our files). Tests do not rely on its success. Pushed base/kernel-reach for a full run.
- 2026-12-25T05:25Z Full run 51731672219 on base/kernel-reach started; waiting for it (end: 90 minutes).
