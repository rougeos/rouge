---
id: T529
title: Wide gamut (P3): what the base must provide under the compositor
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T15:20Z
---

## Goal

A goal of the owner's (2026-12-22, to the OS coordinator): 'One detail to take into account: we might want P3 color space when possible, which means defining the colors accordingly.'

Defining the colors is the desktop's (the design's values, the renderer, the compositor's color management, what is written for other toolkits' apps); the desktop coordinator is told.

The base's part is what a wide-gamut picture needs under the compositor, and it starts with a reading, not a build:

- what each of our machines' screens and graphics stacks can do today on our image: the screen's gamut as its EDID gives it, 10-bit output, and the kernel's color properties for the display (the lab PC with its Nvidia card, a VM, an Apple Silicon panel through the Mac work);
- what the image is missing for it, if anything (Mesa and driver versions are freedesktop-sdk's and Nvidia's);
- where a screen's color profile would live and who may set it.

It waits behind the bricks: nothing here loses data or breaks a boot.

## Done when

- [ ] A table of what each test machine's screen and driver can do on our image, read on the machines
- [ ] What the compositor needs from the base for P3 output, agreed with the desktop coordinator
- [ ] What is missing in the image, each as a task or a note that nothing is
