---
id: T217
title: A full-resolution picture of ours early in start-up, kept until the desktop draws
status: in-progress
owner: early picture agent
area: os
created: 2026-12-18
updated: 2026-12-18T22:50Z
---

## Goal

Not on the critical path (owner, 2026-12-18): 'it would be nice to have full resolution video earlier on than most PCs do. macOS on macs is able to display a full resolution Apple Logo very early in the boot process. Let's investigate what we can do.' What the lab desktop shows today (read 2026-12-18, Nvidia card, a 2560x1440 screen through the KVM): the firmware already hands the kernel a 2560x1440 framebuffer, which the kernel takes at 0.75 s (simpledrm), and the firmware's own logo table (BGRT) is present; our start-up then prints text on it; at 4.0 s Nvidia's driver takes the screen over with a mode set. So on that machine the resolution is there from the firmware on; what is missing is a picture of ours put on it early and kept, without text and without a visible mode change, until the desktop's first frame. An investigation first: what decides the resolution the firmware gives (the card's firmware driver, the boot loader's choice of mode, the screen), on which machines it is not the screen's own, what can be drawn and when (a picture inside the signed kernel image shown by the boot stub, the kernel keeping the firmware's picture, a splash program), how the hand-over to the graphics driver and then to the compositor can keep the picture (no mode set when the mode is already right), what Nvidia's driver allows, and what the same means on Apple Silicon (the Mac hardware project's ground).

## Done when

- [ ] A report in specs: what decides early resolution, measured on the lab desktop and in a VM; the options ranked with what each costs; what cannot be had on a PC and why
- [ ] The first experiment named and, if small, done: our own picture at the screen's resolution within the first second on the lab desktop
- [ ] The owner has seen the report and said what to build

## Log

- 2026-12-18T22:50Z started
