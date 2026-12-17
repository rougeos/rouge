---
id: T069
title: Graphics on the lab desktop: first accelerated picture from our OS
status: in-progress
owner: graphics agent
area: os
created: 2026-12-17
updated: 2026-12-17T06:13Z
---

## Goal

Nothing graphical has run on our OS on real hardware yet: the image boots to a text console. The first step towards a desktop is the graphics stack in the image and proof that it works on the lab desktop: the kernel's display path, Mesa for Intel and AMD, Nvidia's graphics libraries beside its driver (they are not in the image yet), a seat for the session, and one accelerated full-screen test program drawing on the RTX 5080. The desktop session's compositor then has something to run on. Starts when the Nvidia product image (T052) has landed, since both touch Nvidia's files.

## Done when

- [ ] The graphics libraries are in the image: Mesa, and Nvidia's on the Nvidia image
- [ ] An accelerated test program draws on the lab desktop's screen with Nvidia's driver, checked through the KVM
- [ ] The same in a VM without a graphics card (software rendering), as a test in every build
- [ ] What the desktop session's compositor needs from the image is written down and agreed with the kit coordinator

## Log

- 2026-12-17T06:09Z From the kit coordinator, what the compositor needs (its expectation, not yet proven; nothing of ours has driven a real screen so far, the compositor proof ran headless only). Compositor: OpenGL ES through EGL on GBM, the kernel's display path with atomic modesetting, libdrm, libgbm, udev, libinput, libseat, libxkbcommon with its keyboard data, wayland, pixman as the processor fallback, a cursor theme. Apps: Vulkan first with OpenGL ES as fallback, so a Vulkan loader and drivers (Mesa's, a software one, Nvidia's), fontconfig, freetype, fonts. Nvidia: its own driver with GBM and modesetting on, and shared buffers between Vulkan apps and an OpenGL ES compositor: the riskiest part, to test first. Kernel: display drivers for the lab's cards, simpledrm, evdev, uinput. Later: PipeWire, a session bus, XWayland. First proof on hardware: the stock Smithay example compositor (anvil, udev backend) built as an element, with both drivers; then a minimal variant of our own compositor from the kit side. How a session starts after sign-in is not designed: to settle together
- 2026-12-17T06:09Z checked: What the desktop session's compositor needs from the image is written down and agreed with the kit coordinator
- 2026-12-17T06:09Z Unticked in spirit: item 4 is a first list only; it is agreed when the kit side has checked it against a real build
- 2026-12-17T06:09Z unchecked: What the desktop session's compositor needs from the image is written down and agreed with the kit coordinator
- 2026-12-17T06:09Z Correction by the coordinator: item 4 was ticked too early and is unticked. The list above is a first one; the item is true when the kit side has checked it against a real build of the compositor
- 2026-12-17T06:13Z assigned: graphics agent
- 2026-12-17T06:13Z started
- 2026-12-17T06:13Z Owner, 2026-12-17: start now, with the stock Smithay demo first: plain, with Nvidia's driver, and with apps drawing through Vulkan on a compositor drawing through OpenGL ES. No longer waits for the Nvidia product image; the Nvidia graphics libraries are added by the Nvidia agent on its branch. Found on the lab desktop: its only visible graphics card is the RTX 5080 (the processor's own graphics do not appear), so 'plain' there means the open-source driver on the same card; the image already carries Mesa's EGL and OpenGL ES, GBM, libdrm, libseat, the Vulkan loader and the Wayland libraries
