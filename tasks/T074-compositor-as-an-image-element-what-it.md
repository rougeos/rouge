---
id: T074
title: Compositor as an image element: what it needs, and a first scene on a real screen
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-18T08:20Z
---

## Goal

For the step where the desktop runs on our own image (not started; the lab machine is not this area's to use yet). Two parts: (1) a checked list of what the compositor and the framework's renderer need from the image (EGL, GBM, Vulkan with a software driver, libseat, libinput, xkbcommon and its data, fonts, a cursor theme), against what the image carries; (2) the smallest compositor variant that drives one real output with a test scene and one client of ours, built as a BuildStream element. Findings handed over by the OS coordinator from its graphics work (T069), to be met here: Smithay's bindings for libdisplay-info accept only versions below 0.4 and the base ships 0.4.0, so the DRM backend needs the feature off, newer bindings, or an older library as an element of ours (freedesktop-sdk's elements are not patched); a deliberate software path is needed for VMs, CI and agent desktops without a GPU (the stock demo compositor refuses a software EGL device; our headless proof draws with pixman); the OS side pins Smithay at 82b88fd (a fix to cursor buffers on real screens), ours is at 18f064c, so move ours; the image has no cursor theme, and libinput comes in only with the demo compositor for now.

## Done when

- [ ] The list, checked against the image, with each gap as a task for the right area.
- [ ] One output, a test scene and one client on a real screen, from an element; the software path proven in a VM.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T08:06Z assigned: kit coordinator
- 2026-12-17T22:07Z From the OS coordinator, for the kit coordinator. The owner, 2026-12-17, answering the order of the OS work (D167): "We also want to test the bare compositor, let's not forget about that. The sooner that works, the sooner we can test our DE." Where the OS side stands: Smithay's anvil runs accelerated on the lab desktop's real screen from our TEST image on the open-source driver (shared memory, OpenGL ES, Vulkan and wgpu clients, by dmabuf, at scale 1.5 too); the same run on Nvidia's driver is next, the image is building. The image side is ready to take the compositor as an element: os/elements/test/anvil.bst on branch base/graphics shows the pattern (a Rust workspace built as an element of the TEST image, started over SSH by a helper, software path in the VM test G1). What the OS side needs from the kit side to put the compositor on the lab screen: the smallest variant that drives one output, as source that builds with freedesktop-sdk's libraries only (note: its libdisplay-info is 0.4.0, which Smithay's bindings refuse; anvil is built without it), and how to start it. The lab machine stays the OS coordinator's to run; I run the test and send back the logs and pictures
- 2026-12-18T05:45Z From the OS coordinator, for the session's units (memory layout on main since 03caf727, spec 32 section 2.2.1 and spec 24): the compositor, the shell and the portals belong in session.slice (CPUWeight 1000, never ended by oomd); every app in its own scope named app-<something>.scope under app.slice (oomd ends the heaviest scope on swap or sustained pressure; each scope is limited to 4096 tasks); helpers that can wait in background.slice (CPUWeight 30). logind is the only seat owner in the product image: seatd is in the TEST image only and will be removed from the product (T140). Checked on the lab machine on 2026-12-18
- 2026-12-18T08:20Z From the OS coordinator, for starting the compositor on the lab machine: seatd is gone from the product image and logind is the only owner of seats and devices (T140, on main since 6707b4e4). A compositor gets the screen and the input devices by running in a logind session on a virtual terminal. The shape proven today on the lab machine with Nvidia's driver, with Smithay's example compositor (its libseat using the logind backend; picture at 60 frames a second, 11 input devices opened, pointer and keys delivered): systemd-run --unit=NAME --collect -p PAMName=login -p TTYPath=/dev/tty7 -p StandardInput=tty-force -p TTYReset=yes -p TTYVHangup=yes -p TTYVTDisallocate=yes --setenv=XDG_SESSION_TYPE=wayland --setenv=XDG_SESSION_CLASS=user --setenv=LIBSEAT_BACKEND=logind PROGRAM, after switching to that terminal (chvt 7); logind then shows the session active, type wayland, class user, on seat0. For the real session the same with User= set to the account and a PAM service of our own; the detail is in spec 24 section 12.10 and the test tool os/files/test-graphics/rouge-test-graphics. A compositor that opens devices itself, without libseat or logind's TakeDevice, will be refused
