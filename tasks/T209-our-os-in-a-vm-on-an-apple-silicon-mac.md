---
id: T209
title: Our OS in a VM on an Apple Silicon Mac, with a screen
status: in-progress
owner: mac vm agent
area: os
created: 2026-12-18
updated: 2026-12-18T22:43Z
---

## Goal

Brick 2 of the plan (specs/os-plan.md): the desktop is developed on Apple Silicon Macs, so our OS must run there in a virtual machine with a screen. Today the aarch64 TEST image boots under QEMU on the Mac to a text console (checked 2026-12-18) and the graphics test has never run on aarch64. Wanted: one command that takes an aarch64 TEST image from a CI run, makes its disk and starts it under QEMU with a graphics device, the test compositor drawing on it (software rendering is acceptable; say what acceleration is possible), reachable over SSH; and the written steps to open the same disk in UTM by hand. No window is opened on the owner's Mac by an agent: the proof is a picture taken from the VM's screen.

## Done when

- [ ] One documented command builds the disk from a CI artifact and starts the VM on an Apple Silicon Mac; SSH works; state survives a restart
- [ ] The test compositor and a client draw on the VM's screen (picture kept); the graphics VM test runs on aarch64 in CI or the reason it cannot is written
- [ ] Steps for UTM written and tried as far as can be without opening a window; what is untried is said
- [ ] Checked by the coordinator and merged

## Log

- 2026-12-18T22:43Z started
- 2026-12-18T22:43Z started
