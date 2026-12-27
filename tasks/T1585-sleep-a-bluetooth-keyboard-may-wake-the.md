---
id: T1585
title: Sleep: a Bluetooth keyboard may wake the computer, a mouse or a headset may not
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T06:47Z
parent: T090
---

## Goal

A person with a Bluetooth keyboard can wake their computer with it, as with one on a cable. A mouse, a headset or a phone does not wake it.

Today no Bluetooth device wakes a computer with our image (spec 22, section 12.6). It matters most for a computer with no other keyboard: a desktop, or a laptop that is closed beside a monitor (T1569).

To find out first: which layer decides it (the controller's right to wake, and what the Bluetooth service allows for each paired device), and whether a keyboard can be told from a mouse there. What it costs in power while asleep is measured before it is switched on.

## Done when

- [ ] It is written down which layer decides, and what a controller that listens costs while asleep
- [ ] A paired keyboard wakes a real computer; a paired mouse and a headset do not
