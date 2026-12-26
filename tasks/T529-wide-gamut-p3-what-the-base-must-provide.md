---
id: T529
title: Wide gamut (P3): what the base must provide under the compositor
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-25T09:56Z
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

## Log

- 2026-12-22T15:32Z Coordinator: a second goal of the owner's, the same day, to the OS coordinator: 'Other desktop goal: we will need to support color profiles, for image professionals.' It widens this task's third point. The base's part of it:
  - where a screen's profile is kept (the image's defaults, the machine's, a person's own), and who may set one, a person for their session or only an administrator for the machine;
  - what applies before anyone has signed in (the login screen), if anything;
  - how a calibration app, sandboxed like any other, reaches a measuring device on USB: a device permission under the ceiling (D190), not the whole bus;
  - whether an existing profile service is brought into the image or the compositor keeps profiles itself: the desktop's choice, with what each costs the base.
  - Applying a profile and telling apps about it is the compositor's and the settings': the desktop coordinator is told
- 2026-12-22T16:07Z Coordinator: the desktop coordinator's provisional list of what the compositor would want of the base (its study T531 is queued; nothing verified on a machine):
  - 1. From the kernel, per connector: the EDID, 'max bpc' settable to 10, the 'Colorspace' property, and the color pipeline per plane or per CRTC (degamma, a 3x3 matrix, gamma). Which driver exposes which is this task's table; the least is expected of the lab card's proprietary driver.
  - 2. In the image: a library that reads ICC profiles and builds transforms (lcms2). The transform itself is the compositor's shader; no color daemon is planned.
  - 3. A place for profiles: none shipped beyond sRGB and P3 (which need no file); a machine-wide writable place under /var for one an administrator or a calibration tool installs (the base names it); a per-user one. Which profile a screen uses is a setting of the session, keyed by the screen's EDID identity; no service of the base needs to know.
  - 4. Nothing for other toolkits' apps: the standard color-management protocol, or sRGB.
  - 5. HDR is not asked; note it if the reading turns it up
- 2026-12-22T16:07Z Coordinator: two facts read on the lab PC while runs waited (main's dev image): lcms2 is already in the image (liblcms2.so.2.0.19, from freedesktop-sdk), so point 2 of the desktop's list needs nothing new; and the image has edid-decode but no tool that lists a connector's DRM properties (no modetest, no drm_info), so the table needs one brought in or a few lines of our own. To know for the table: the lab PC's only screen is the KVM's capture input, so its EDID describes the KVM, not a panel: the lab can show what the driver exposes, not what a wide-gamut screen reports. Nothing else done; the task stays queued
- 2026-12-22T16:08Z Coordinator: the tool for the table is the desktop's T537: a read-only request on the compositor's control socket that lists each connector's properties (with its CRTC's and primary plane's) and what the EDID says of gamut and bit depth. When it is on main and in a pin, I read it on the lab PC
- 2026-12-22T17:22Z Coordinator: the desktop's tool is on main (b5a4aa8a, its T537): on the compositor's control socket, {"cmd":"display_properties"} answers for each connected output the connector's, CRTC's and primary plane's properties with values and ranges, and the screen's color data from its EDID, with nothing that names a screen. Not yet seen on a real screen by anyone. It reaches an image with the next desktop pin; the lab reading (which properties the proprietary driver exposes) is done then. To settle when the table is written: property names of a driver are public kernel interface and belong in the table; what a particular Apple panel reports is an observation of that hardware and stays with the Mac work's private notes
- 2026-12-23T06:55Z Coordinator: from the desktop coordinator (#3957): every app may use the window blur (the owner on T609: 'Yes, every app may use it'), so no protocol of the material is kept from a sandboxed app. For the base: the graphics test sees translucent windows from the next pin on
- 2026-12-23T06:55Z Coordinator: the entry above belongs to T611 and is written there; it does not concern colors
- 2026-12-24T08:43Z The Apple column is read on a Mac: the driver offers a color matrix but no tone curves, and 10-bit and half-float pictures on the main plane. So converting colors is the compositor's work there. The built-in screen's own readings stay in the Mac work's private notes.
- 2026-12-25T09:56Z The test PC's column is read, on main's image with the desktop's sixteenth build before last, through the compositor's display_properties.
  - For the whole screen the Nvidia driver offers what a color conversion needs: a curve in (1024 steps), a 3x3 matrix and a curve out (1024 steps).
  - The desktop's picture has the same of its own (a curve in, a matrix), and more for HDR, under names that only this driver has.
  - The number of bits a color is a property of this driver's own (6, 8, 10, 12 or automatic). The usual 'max bpc' is not there.
  - The usual 'Colorspace' has BT.2020 only, no P3. So a P3 screen is driven with the conversion, not by telling the screen.
  - Nothing is missing in the image. The screen's own data there is the KVM's and says nothing about a real panel.
  - Left for the table: a virtual machine.
- 2026-12-25T09:56Z Correction to the entry before: the image read was the one with the desktop's fifteenth build.
