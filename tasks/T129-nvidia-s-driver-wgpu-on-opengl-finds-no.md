---
id: T129
title: Nvidia's driver: wgpu on OpenGL finds no adapter, and kmscube's old mode-setting call is refused
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T02:05Z
---

## Goal

Two things did not work with Nvidia's driver on the lab desktop on 2026-12-17 (spec 28 section 10.7), neither in the compositor's path, both left unexplained.

(1) wgpu forced onto its OpenGL backend finds no adapter ('gl not compatible with provided surface'), while the same client works on the open-source driver and wgpu on Vulkan works on both.

It matters if an app or the framework ever falls back to OpenGL on an Nvidia machine.

(2) kmscube's default (the old mode-setting call) is refused with 'failed to set mode: Invalid argument'; with atomic mode setting it starts without error, but its picture was not confirmed on the screen.

Find the cause of each, in a few minutes of lab time per try, and say whether anything in the image is missing (an EGL platform file, a library) or whether it is the driver's own limit.

## Done when

- [ ] The cause of each is known and written in spec 28, with a fix in the image if there is one
- [ ] kmscube with atomic mode setting is seen drawing on the lab screen with Nvidia's driver, or the reason it cannot is known
