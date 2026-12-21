---
id: T292
title: Compositor: display scales between 1x and 2x, exact and drawn-at-2-and-shrunk, with a switch
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T05:23Z
---

## Goal

The owner, 2026-12-21 (T268): "we'll also do a test with a full 2x scale that we scale down. I haven't fully decided. Avoiding this kind of pixels is also why there are benefits to that approach."

So the compositor offers both ways of reaching a scale between 1 and 2, with a switch to compare them on a real screen:

- exact: an app that can draw at any scale draws at the exact scale and is shown one for one (D205's trial);
- the macOS way: every app is told 2, and the screen's picture is shrunk.

It also offers the scales of D208 (steps of 25 percent nudged so the screen divides into whole points), picks the default from the screen's density, and rounds positions consistently.

Placed after fullscreen and window frames in the desktop's plan; it needs a real screen between 1x and 2x to judge.

## Done when

- [ ] The compositor runs at 1.25, 1.5 and 1.75 in both ways, switched without a restart
- [ ] Checks: a window's pixels one for one in the exact way; no gap or blur between neighbors at 1.5
- [ ] The owner has compared both on a real screen

## Log

- 2026-12-21T04:12Z assigned: coordinator
- 2026-12-21T05:23Z started
- 2026-12-21T05:23Z assigned: display scale agent
