---
id: T289
title: Display scale: examples to look at, exact beside shrunk, and the 1 pt line
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T03:41Z
---

## Goal

The owner chose, as trials, that apps able to draw at any scale draw at the exact one (T268, 1a) and that a 1 pt line is the nearest whole number of device pixels between 1x and 2x (4b), and asked for examples to look at: 'you can also show me examples. The Macbook native screen is scaled, so that can be one way to test.' Show, in the canvas, our own interface at 1.25, 1.5 and 1.75 drawn at the exact scale beside the same drawn at 2 and shrunk (the macOS way), one picture pixel on one screen pixel when the canvas is on a screen running at exactly 2, and the three ways to draw a 1 pt line; and draft the decision record for the two trial choices.

## Done when

- [ ] A canvas entry shows exact beside shrunk at 1.25, 1.5 and 1.75, light and dark, with small text, a hairline, an icon and a rounded corner in view, and a check proves that a picture's pixels reach the window unchanged at scale 2
- [ ] The entry shows a 1 pt line drawn the three ways (one device pixel, nearest whole pixels, exact width) at each scale
- [ ] The decision record for 1a and 4b is drafted, with what stays open (the scales offered, X11 apps)
- [ ] The owner has looked

## Log

- 2026-12-21T03:41Z Started. Read the proposal, the research scripts under build/t268, the image element (decoded at its box x scale; fit fill in a box of half the picture's pixels at scale 2 asks for the picture's own size) and the renderer's line rule (border widths floored to whole device pixels, line_width in the fork's pixel_snap/edges.rs). D205 is free on origin/main. Building the Mac native module for this worktree (nice 15) to render the scene off screen.
