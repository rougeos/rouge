---
id: T573
title: Compositor: draw only the part of a shell piece's surface that it has drawn into
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-22
updated: 2026-12-22T22:33Z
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

## Log

- 2026-12-22T20:08Z assigned: bar agent
- 2026-12-22T20:08Z Given to the bar's agent, after the bar's overlay lands; its design comes to the coordinator in ten lines before any code.
- 2026-12-22T20:09Z The design, agreed with the coordinator before any code: a small private protocol offered only to the shell's own pieces, one request listing the rects a surface draws into, applied with the surface's next commit; the compositor crops the surface to them (at most 8, clamped; more means the whole surface). The piece declares the rects itself, as a prop; nothing is worked out from what the renderer drew, so a shadow cannot be clipped quietly. No change to the renderer fork. Both outside readers read the protocol and its handling before it merges. A check compares the bar's pictures with the prop on and off: identical.
- 2026-12-22T22:28Z started
- 2026-12-22T22:28Z assigned: t194-overlays
- 2026-12-22T22:32Z Started on branch kit/t573-drawn-areas, from main with the bar's half (91b544f6).
  - The protocol rouge-shell-piece-v1.xml and its handler drawn.rs are written (5c425bca) and sent to the coordinator for the two outside readers, before any wiring or build.
- 2026-12-22T22:33Z Started by the bar's agent on kit/t573-drawn-areas. The protocol's XML and its handler are written, not wired and not compiled; the coordinator read both and sent them to both outside readers before anything more is built.
  - The coordinator's own points went to the agent: no entry inserted on every surface's commit, the layer's box damaged when the declared part changes (with a check in both directions), every other reader of a layer's elements listed, and the frame cost measured before and after.
- 2026-12-22T22:33Z started
