---
id: T065
title: Screenshot and screen capture tool, with window shadows
status: queued
owner: apps coordinator
area: apps
created: 2026-12-17
updated: 2026-12-27T03:19Z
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
- 2026-12-23T11:03Z The owner in T607 on 2026-12-23
  - “We will need a comprehensive screenshotting tool. We can add these to the future task. We’ll discuss the exact feature set when work starts on it.”
  - Bring scrolling capture, text from a region and redaction to the design discussion alongside D161 and Q158. The list of extras is open.
- 2026-12-27T03:19Z From T1139, for the design of this tool (kit/docs/proposals/hidden-from-captures.md): what a capture shows of a window that is hidden from captures. A proposal, nothing built.
  - In a screenshot of the screen or of an area, in a recording and in a shared screen: a flat shape in the window's place, with a sign that it is hidden on purpose, and no name or title.
  - In the person's own screenshot of that one window, picked in our tool: the window as it is.
  - A password field of ours is covered in every one of them, the field alone and not its window.
  - Where one window is chosen for sharing, a hidden one is in the list and cannot be picked, and the list says why.
