---
id: T065
title: Screenshot and screen capture tool, with window shadows
status: queued
owner: apps coordinator
area: apps
created: 2026-12-17
updated: 2026-12-18T22:46Z
---

## Goal

The owner's goal (D161): a built-in screenshot and screen capture tool with the same flexibility as the one in macOS, where a capture of a window includes the window's shadow, in a PNG.

The shadow is drawn by our compositor, so the compositor must be able to render one window with its shadow on a transparent background; the tool is part of the desktop.

Open points are in tracker Q158.

## Done when

- [ ] The modes it covers are confirmed with the owner (video recording in particular)
- [ ] The compositor can capture one window with its shadow on a transparent background
- [ ] The tool: screen, area and window; to a file or the clipboard; with shortcuts

## Log

- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
