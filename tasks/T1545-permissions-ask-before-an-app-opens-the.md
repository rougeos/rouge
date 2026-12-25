---
id: T1545
title: Permissions: ask before an app opens the camera directly, instead of never allowing it
status: in-progress
owner: t1545-camera
area: os
created: 2026-12-25
updated: 2026-12-25T11:26Z
parent: T277
---

## Goal

An app that opens the camera directly, and does not know the camera portal, should not be shut out for good: the person is asked, and a yes gives it the camera and nothing else.

A wish of the owner's, passed on by the Flatpak coordinator on 2026-12-25 and not in the owner's own words here. The two directions named in it:
- the system notices when such an app opens a camera, and asks then;
- the app's package says which kinds of device it wants out of "all devices", where the app has no portal support.

Where it stands today: a package that asks for all devices gets the graphics card only (D184, D190). Cameras go through their portal, which asks each time.

This is a reading and a design first. A device given to an app is the owner's ruling, one kind at a time (D184).

## Done when

- [ ] Counted: how many Flathub apps ask for all devices, and which kind of device each of the most used ones is after (camera, game controller, serial port, security key)
- [ ] The ways to ask at the moment of opening compared on our kernel and Flatpak, each tried small: what the app sees while the question is open, what a no looks like to it, and what happens when the yes is taken back while the camera runs
- [ ] How a package names the device kinds it wants, without a change that only our Flatpak understands if there is a way around it
- [ ] The camera's sign in the menu bar (T110) shows such an app like any other
- [ ] The owner has the choice, with a recommendation

## Log

- 2026-12-25T11:01Z assigned: t1545-camera
- 2026-12-25T11:01Z started
- 2026-12-25T11:03Z Counted from the stored Flathub metadata (x86_64): 811 of 4224 apps ask for all devices, 46 for input, 2 for usb. Sorted the 60 most installed of them by the device each is after (a judgment, not a test).
- 2026-12-25T11:17Z Trials in a VM of our image (kernel 7.4): seccomp can hold an open and answer it; fanotify permission events never fire for a device node; a CUSE device refuses mmap; a node can be bound into a running sandbox, but an open file outlives taking it back. Read: our runtime's PipeWire is built without the V4L2 shim. Next: try a loopback camera in a throwaway Fedora VM.
- 2026-12-25T11:26Z Reading and design done and handed to the coordinator. Recommendation: a stand-in camera per app (a loopback device), black until the person says yes; tried in part in a throwaway Fedora VM. Not tried: that module on our 7.4 image, a PipeWire feed, a real app or camera. Two questions for the owner are written. Nothing built into the image, nothing pushed.
