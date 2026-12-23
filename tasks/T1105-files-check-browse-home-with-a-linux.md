---
id: T1105
title: Files — Check Browse Home with a Linux assistive client
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:20Z
parent: T118
---

## Goal

T1013 and T1001 now limit the read-only browser’s Open action to folders. The regular Home runs do not attach a screen reader. Check what an assistive client actually receives from Files over AT-SPI. Record whether a real reader is available separately from a bus inspection.

Use an isolated Linux desktop, a private session bus and generated Home. Leave the owner’s desktop, VM sessions and settings untouched.

## Done when

- [ ] Read the actions and names for files and folders with an assistive client. Confirm a selectable document has no Open, a folder offers it once and a change of kind updates the actions. Keep keyboard and ordinary selection usable.
- [ ] Check the spoken or braille output with an actual reader if available. If the environment lacks one, identify the remaining verification and keep it open. Distinguish a fixture, the public bus, the screen reader and the installed image.

## Log

- 2026-12-23T23:20Z started
