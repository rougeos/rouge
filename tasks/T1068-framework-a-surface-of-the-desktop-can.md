---
id: T1068
title: Framework — a surface of the desktop can have the material, first the launcher
status: queued
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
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
