---
id: T573
title: Compositor: draw only the part of a shell piece's surface that it has drawn into
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T20:06Z
---

## Goal

The menu bar's surface is 126 pt tall so that an overlay can come out of the bar with no wait, and all but its top 28 pt is clear when nothing is out.

Measured on 2026-12-22 (T555, the bar's frame-cost script, 2560x1600 at scale 1.75, a window moving under the clear part):

- CPU painter: 4.05 ms a frame with the 28 pt bar, 7.42 ms with the 126 pt one (worst 7.84 and 11.89).
- GPU painter: 0.23 against 0.27 ms, within noise.

The compositor blends every row of the clear part wherever the screen under it changes. A keyed shell piece knows which part of its surface it has drawn into; the compositor should draw only that.

More pieces will have clear margins (notifications, the control center, the launcher), so this is the compositor's to solve once.

## Done when

- [ ] A keyed shell piece tells the compositor which part of its surface is drawn, on its feed, and the compositor draws nothing outside it
- [ ] On the CPU painter the 126 pt bar with nothing out costs within 10% of the 28 pt bar with a window moving under it (the bar's frame-cost script), and no more on the GPU painter
- [ ] A piece that draws outside what it declared is clipped, never trusted: a check
- [ ] Checked by the coordinator and on main
