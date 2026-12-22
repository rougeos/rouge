---
id: T431
title: Compositor: the desktop's rounded corners under the bar, and the focused window for the shell's pieces
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:53Z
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

## Log

- 2026-12-22T04:36Z The agent's reading, approved by the coordinator before building.
  - The corners: the area is the output less the space reserved at the top edge. Drawn as small black pieces whose alpha is one minus the same continuous-curve coverage as a window's corner, above the windows and the pieces inside the area (a strip, a dock), under the bar, the overlays and the pointer. No corners under a full-screen window. Input unchanged. Never a whole-output frame.
  - The setting, on the control socket only for now: the radius in points (0 is off, and off is today's picture exactly) and all four corners or the top two. Its home later is the desktop's settings.
  - Known limit, accepted for now: a menu of a window that opens under a corner is cut like its window.
  - The focused window for the shell's pieces: a descriptor handed only to the processes the compositor itself starts as pieces, lines of JSON (a version line, then the focused window's app id and title at each change). No socket on disk; an app gets nothing. The limit written down: another process of the same person that can inspect a piece could read through it, as with the piece's own display connection.
- 2026-12-22T04:40Z started
- 2026-12-22T04:53Z Step 1 pushed: kit/t431-desktop-corners, cd06a4cc (the checks alone) and 00183563 (the corners); desktop run 50976000370.
  - The checks were seen failing on the base: no desktop_corners on the control socket, nothing drawn.
  - On the build machine, the new step passes on both renderers at 1, 1.75 and 2 and the shrink way. The corners are within 1 of 255 of the curve (exact ways), and off is the picture before, byte for byte.
  - Frame drawn in full at 1: pixman 0.62 ms on against 0.29-0.36 ms off; gles 1.18-1.36 on against 0.99-1.21 off.
  - Unit checks: the Rust coverage agrees with the shader's formula to under half a level; clippy is clean.
  - Found on the way, not mine: in the shrink way on pixman, the right and bottom edges land up to a pixel and a half from where gles puts them; noted in the README.
