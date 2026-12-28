---
id: T2328
title: Thunderbolt and USB4 docks, disks and displays work, and are let in by a rule
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T08:10Z
---

## Goal

Somebody plugs a Thunderbolt or USB4 dock, disk or display into the computer and it works, and nothing they plug in can reach the computer's memory.

Today a device's memory access is already held to what its driver gave it (`intel_iommu=on`, and the same on the other processors). What is missing is who lets a device in: the kernel waits for a yes before it opens the fast connection that a dock's network, its disks or an outside graphics card use, and nothing in our image gives it. Such a dock charges and shows a picture, and its other parts stay dead. An external disk in a Thunderbolt case is not listed either (os/docs/external-disks.md).

To settle: whether a device is let in by itself where the memory protection is there, or asked about once, and what other systems do; what happens before anybody has signed in and behind the lock; and that another computer at the other end of the cable gets nothing.

## Done when

- [ ] What macOS, Windows and the Linux desktops do is written down, with a proposal; the rule for who is let in goes to the owner
- [ ] A dock's network and disk work after it is plugged in, at a start with it plugged in and after a sleep; tried on real hardware
- [ ] Where the memory protection is not there, no device is let in by itself; shown by a test
- [ ] An external disk in a Thunderbolt case is listed as external

## Log

- 2026-12-28T08:10Z From the Macs' side: the memory protection is always there, and their docks follow the same rule of being let in as on other computers.
