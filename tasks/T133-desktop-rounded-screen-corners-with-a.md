---
id: T133
title: Desktop: rounded screen corners with a top bar that follows them, as a switch to try
status: in-progress
owner: desktop look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T02:28Z
---

## Goal

The owner, 2026-12-18: "I'd think that I'd like to try the look of for the desktop: rounded corners for the entire desktop (with curvature continuity). And adapting the topbar in consequence to that. It might be an option, and maybe only on laptops." A look to try, not a decision: in the canvas's desktop entries a switch rounds the four corners of the whole desktop with continuous-curvature corners (black outside them, as a display's bezel), at a few radii, and the top bar adapts (its items clear the curve, its ends follow it). Shown also: a window filling the screen and the dock near the bottom corners. Default stays square. What it would mean in the real compositor (drawn above everything, left out of screenshots and screen sharing, per display, off on external displays) is written down as notes for the shell work, not built.

## Done when

- [ ] A switch on the desktop entries: square (default) and rounded at two or three radii, light and dark, with the top bar adapted; pictures looked at
- [ ] Notes for the compositor: where the corners are drawn, screenshots, per-display and laptop-only, full-screen apps
- [ ] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T02:25Z started
- 2026-12-18T02:28Z Branch kit/t133 from origin/main (5bd4d9a). Read both desktop entries. The renderer's rounded clip already follows the continuous curve (a superellipse of 1.25 r, the windows' curve), so no Rust change. Plan: the switch below the Materials desktop (its picture unchanged at the default), the mask as a wrapper, two small props on the desktop (the bar's frame, the windows' places for the cases). Pictures from a headless canvas on a build machine, with the native module of main's workflow run (no local compile).
