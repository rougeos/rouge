---
id: T014
title: Window corners as large as macOS 27's
status: in-progress
owner: motion agent
area: kit
created: 2026-12-16
updated: 2026-12-17T01:24Z
---

## Goal

The owner: "I'm going to want bigger rounded corners on the window itself to match macOS 27. With curvature continuity of course." Measured in the test VM and set as one token that everything in a window's corner follows.

## Done when

- [ ] The radius and shape measured on macOS 27.
- [ ] One token; a compare entry beside today's 12 pt.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T01:16Z moved from the components agent to the motion agent, to run in parallel with T012 (owner, 2026-12-16: still seeing the old window style)
- 2026-12-17T01:16Z started
- 2026-12-17T01:24Z Measured in the test VM (macOS 27.0.1, scale 1): AppKit reports a corner radius of 16 pt for every window kind tried (title bar only, unified toolbar with items, toolbar with sidebar, full-size content, compact toolbar, inactive); the captured masks are identical across kinds and between top and bottom corners. Fitted to the mask (outermost pixel row left out: it is lighter, a hairline): our continuous corner fits best at a nominal 17.8 pt, largest gap 0.20 pt; at a nominal 16 it is 1.28 pt off; a circle fits at 16.8 with 0.43 pt; the commonly published iOS-style continuous corner at 16.55 with 0.25 pt.
