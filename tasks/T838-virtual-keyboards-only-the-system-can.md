---
id: T838
title: Virtual keyboards: only the system can make one
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T16:40Z
---

## Goal

A program that runs as the signed-in person, outside a sandbox, can make a virtual keyboard and type into every other app. It could press the button of a permission dialog.

The guarantees (spec 32) say no user process can open `/dev/uinput`. That was checked before the game controllers' rules came into the image (freedesktop-sdk's steam-devices, in rouge/system.bst): one of its lines gives the device to whoever is signed in.

Found on the test machine on 2026-12-23, while preparing the Quick Look measurement (T102). Sandboxed apps are not affected: none of them is given the device.

## Done when

- [x] In every image, only root can open /dev/uinput, after a start and after a sign-in
- [x] Game controllers keep the access they have today
- [x] A test of the image refuses the device to the signed-in person, and spec 32 says what is checked

## Log

- 2026-12-23T13:51Z Coordinator: built on branch base/virtual-keyboard (3bf19c0f2), not pushed; it goes with the next image change (T782), so that one run covers both.
  - The rule comes from the game controllers' package. A later rule of ours could not take it back, because the line also marks the device for the login service at start-up. So our own element installs the package's rules without that line.
  - Tried on the test machine: with the line gone the account cannot open the device, also after a console switch, and keeps the graphics card and sound. That machine keeps the corrected rule until its next restart.
- 2026-12-23T14:23Z Coordinator: the first run with this change ended at the image: the build's sandbox has no sed, which my element used. Repaired on base/app-look (34b5beccf, read); the full run goes again.
- 2026-12-23T15:14Z checked: In every image, only root can open /dev/uinput, after a start and after a sign-in
- 2026-12-23T15:14Z checked: Game controllers keep the access they have today
- 2026-12-23T15:14Z checked: A test of the image refuses the device to the signed-in person, and spec 32 says what is checked
- 2026-12-23T15:14Z OS coordinator: landing now. Only root opens the device that makes virtual keyboards; the controllers' other rules are unchanged, line for line.
- 2026-12-23T16:40Z OS coordinator: main's full run 51365989487 at fef56bfad is green, 38 jobs of 38. On main.
- 2026-12-23T16:40Z done
