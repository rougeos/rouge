---
id: T1068
title: Framework — a surface of the desktop can have the material, first the launcher
status: in-progress
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:49Z
---

## Goal

The launcher's panel (T972) is opaque. Every other window and menu of ours has the one material (D226), with a blur of what is behind it.

The compositor can already blur behind a surface of the shell. The framework asks for it for windows and menus only.

Needed first by the launcher, then by the notification column and the dock.

The blur's own cost is part of it: the launcher must stay on the screen one refresh after the key.

## Done when

- [ ] A shell surface can take the material, with its shape and its corners, and says so in one place of the page on shell surfaces
- [ ] The launcher uses it; opaque where nothing is blurred, as everywhere
- [ ] Measured: from the key to the screen, with and without, on a runner without a graphics card, and on the list for the test PC

## Log

- 2026-12-23T22:44Z assigned: t310-lock
- 2026-12-23T22:46Z started
- 2026-12-23T22:49Z Read first. The compositor and its protocol already take the material of a shell surface, so no new request is needed.
  - What is missing: the framework keeps the material's state for one window only, and the renderer gives no call for a shell surface's own Wayland surface.
  - A second thing in the renderer: it paints a shadow under a see-through box too, which would darken the launcher's plate.
  - The plan and both small renderer patches are told to the coordinator; the agents of the launcher and of the blur know what changes in their files.
- 2026-12-23T22:49Z Correction: one renderer patch, not two. The renderer leaves a box with a see-through fill clear of its own shadow, and has a switch for a box with no fill (shadow_outside), already in the pin.
