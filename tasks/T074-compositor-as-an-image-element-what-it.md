---
id: T074
title: Compositor as an image element: what it needs, and a first scene on a real screen
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T08:06Z
---

## Goal

For the step where the desktop runs on our own image (not started; the lab machine is not this area's to use yet). Two parts: (1) a checked list of what the compositor and the framework's renderer need from the image (EGL, GBM, Vulkan with a software driver, libseat, libinput, xkbcommon and its data, fonts, a cursor theme), against what the image carries; (2) the smallest compositor variant that drives one real output with a test scene and one client of ours, built as a BuildStream element. Findings handed over by the OS coordinator from its graphics work (T069), to be met here: Smithay's bindings for libdisplay-info accept only versions below 0.4 and the base ships 0.4.0, so the DRM backend needs the feature off, newer bindings, or an older library as an element of ours (freedesktop-sdk's elements are not patched); a deliberate software path is needed for VMs, CI and agent desktops without a GPU (the stock demo compositor refuses a software EGL device; our headless proof draws with pixman); the OS side pins Smithay at 82b88fd (a fix to cursor buffers on real screens), ours is at 18f064c, so move ours; the image has no cursor theme, and libinput comes in only with the demo compositor for now.

## Done when

- [ ] The list, checked against the image, with each gap as a task for the right area.
- [ ] One output, a test scene and one client on a real screen, from an element; the software path proven in a VM.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T08:06Z assigned: kit coordinator
