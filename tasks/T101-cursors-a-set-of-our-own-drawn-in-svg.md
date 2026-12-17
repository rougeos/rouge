---
id: T101
title: Cursors: a set of our own, drawn in SVG
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T23:26Z
parent: T093
---

## Goal

The owner found the open cursor sets outdated beside macOS's (2026-12-17) and asked whether we could draw our own in SVG and render it, "inspired by the more rounded nature of Apple's, and with the accent color for the spinners". First a draft for the direction: the core kinds (arrow, pointing hand, I-beam, the grab pair, two resize arrows, not-allowed, copy, crosshair, and the two busy cursors animated in the accent) in two or three drawing directions, shown on the private review page beside macOS's and the open sets, with try-it pads. The drawings are ours (MIT like the rest), drawn from scratch: rounded and modern, never traced or copied from Apple's artwork. Once the owner picks a direction, all 36 kinds are drawn, and the build renders them to Xcursor files at 24, 36 and 48 px and ships the SVGs for compositors that draw them.

## Done when

- [ ] A draft of the core kinds in two or three directions is on the review page, with the sources as SVG under kit/design/cursors/ and a script that renders them at 1x, 1.5x and 2x.
- [ ] The owner has picked a direction (inbox).
- [ ] All 36 kinds drawn in the picked direction, hot spots set, busy cursors animated, rendered at 24, 36 and 48 px; the page shows the full set.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T23:14Z started
- 2026-12-17T23:14Z started
- 2026-12-17T23:14Z Handed to the cursor review's agent with the owner's words: two or three drawing directions for the core kinds, spinners in the accent as one substitutable color, drawn from scratch (not traced from Apple's), rendered at 1x, 1.5x and 2x onto the private review page beside macOS's. Branch kit/t101.
- 2026-12-17T23:26Z Three SVG drafts (A soft, B crisp, C round; 12 kinds each) in kit/design/cursors/ours/, drawn by ours/draw.mjs; accent read from theme.css and substituted at build; shown on the page in build/t093-page beside macOS, with spinners in three accents. Pushed db5fbe7 to kit/t101; waiting on CI.
