---
id: T431
title: Compositor: the desktop's rounded corners under the bar, and the focused window for the shell's pieces
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:33Z
---

## Goal

The desktop in a rounded area under the menu bar, drawn by the compositor, and what a bar needs to know from it.

The owner, 2026-12-21: "I'd love to have an early version of the menu bar + the rounded corners on the wallpaper."

The look the owner tried in the canvas (T133, the black bar): the wallpaper and the windows sit in an area of their own under the bar, its corners rounded with continuous curvature, black outside them.

In the real compositor that is not the wallpaper's to draw: a window dragged into a corner must be cut by the same curve. So the compositor draws the corners above the wallpaper and the windows.
- Off by default; turned on and tuned on a running session (the radius, which corners), so that the owner can settle the values on the laptop.
- A window that takes the whole screen is not cut.
- The area starts under the space a piece reserves at the top edge.

And one thing a bar needs: which window has the focus (its app and its title), given to the shell's own pieces only, never to an app.

## Done when

- [ ] With the setting on, the desktop's corners are round at any scale on both renderers, above the wallpaper and the windows and under the shell's overlays; a full-screen window is whole; off is today's picture exactly. Unit checks and the headless check, and the frame's cost measured.
- [ ] A piece of the shell learns the focused window's app and title as it changes; a process that is not a piece of the shell cannot.
- [ ] Tried by the owner on the laptop through the trial compositor; their words recorded; the defaults set from what they settle on.
- [ ] Checked by the coordinator and on main.
