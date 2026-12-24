---
id: D161
title: A screenshot and screen capture tool, as flexible as macOS's; a window capture includes its shadow
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D161: A screenshot and screen capture tool, as flexible as macOS's; a window capture includes its shadow

Rouge has a built-in tool for screenshots and screen capture with the flexibility of the one in macOS. A capture of a window includes the window's shadow, in a PNG.

**Status:** decided on 2026-12-17 by the owner, as a goal in the vision. Not designed or built ([Q158](../specs/open-questions.md)).

## The decision, in the owner's words

> "Task to add for the OS vision: screenshot/screen capture tool. With the same flexibility as macOs's that captures the window shadow on a PNG."

## Options considered, and why

The owner stated this as a goal and gave no reason with it. No options were compared.

## What it costs, and what is not known

The orchestrator's observations.

- **What "the same flexibility as macOS's" covers** is the orchestrator's reading until the owner says otherwise: capture of the whole screen, of a selected area and of one window; to a file or to the clipboard; with keyboard shortcuts; a timer; the pointer shown or hidden; a preview after the capture with quick markup; and recording the screen or an area as video. "Screen capture" is read as including video recording, which the macOS tool does; the owner's sentence names only the PNG of a window.
- **The window shadow needs the compositor.** On macOS a window capture is the window with its shadow on a transparent background. Here the shadow is drawn by our compositor, not by the app, so the compositor has to render the window and its shadow alone, without what is behind it, into an image with transparency. The standard screenshot and screen-cast portals that sandboxed apps use do not promise that: they give the screen, an area or a window's contents. So the tool is part of the desktop, with a private path to the compositor; it cannot be an ordinary sandboxed app.
- **Capturing other apps' windows is sensitive.** It belongs with the permissions an app must ask for (D143): the built-in tool is trusted; other apps go through the portal and the user's consent.
- **Agents.** A built-in way to capture one window exactly is also what an agent needs to see an app's window in its own desktop. Not decided; noted for the agent work.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- Open design: tracker Q158. Related: [D143](D143-one-permission-dialog-at-first-launch.md) (permissions), [D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md) (behaviour follows the macOS guidelines).
