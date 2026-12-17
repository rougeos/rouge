---
id: T069
title: Graphics on the lab desktop: first accelerated picture from our OS
status: in-progress
owner: graphics agent
area: os
created: 2026-12-17
updated: 2026-12-17T06:35Z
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
- 2026-12-17T06:19Z Plan (graphics agent): Smithay's anvil (udev backend, EGL, OpenGL ES renderer, no XWayland) built as a TEST-only element from a pinned Smithay commit; one small test client of ours with four modes (shared memory, OpenGL ES through EGL, Vulkan, wgpu 30.0.x with WGPU_BACKEND honoured), each filling its window with a known colour and printing its renderer, frame rate and buffer path; kmscube for the display without a compositor; a TEST-only helper in the image that starts anvil on its own virtual terminal through seatd and runs the clients, used both by the VM test and by the lab script; a TEST-only driver switch (a file on the machine subvolume, read before udev loads drivers); one VM test in integrity.py with a QEMU screenshot, at scale 1 and at a fractional scale. Kit's request taken in: wgpu 30.0.x, each backend through WGPU_BACKEND, adapter and backend printed, one fractional-scale case in the lab script and in the VM test
- 2026-12-17T06:35Z Found in the image: Mesa 26.3.1 from freedesktop-sdk with EGL, OpenGL ES, GBM and Vulkan drivers including lavapipe and nouveau's (NVK), the Vulkan loader, glvnd, Wayland, libinput, libxkbcommon with xkeyboard-config, libseat with seatd running, fonts; the kernel has simpledrm built in and nouveau, virtio-gpu, evdev and uinput as modules. Lacking for the tests: a compositor, test clients, kmscube, and a way to start them from SSH; no cursor theme (anvil falls back to its built-in cursor). Smithay pinned at master 82b88fd (2026-12-16; newer than the kit's 18f064c for a fix to the DRM compositor's cursor buffers on real screens). Test client written (shared memory, OpenGL ES, Vulkan, wgpu 30.0.2) and checked on a headless compositor: all four modes draw their exact colour; wgpu picks Vulkan by default and OpenGL ES with WGPU_BACKEND=gl
