---
id: T1120
title: Preview — Animate zoom commands and follow two-finger gestures with Kit
status: in-progress
owner: Preview interaction agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:56Z
parent: T643
---

## Goal

Owner, 2026-12-23, in T643

Just one thing: let's animate the zoom in/out. And make sure we properly support 2 finger zoom and 2 finger pans in the zoomed image. These should be kit primitives.

Use the shared Kit work in T1118 for toolbar and keyboard zoom, pinch and two-axis pan. Preserve the approved layout and image scale. Keep zoom responsive with the picture already on screen while a sharper copy loads.

Keep this design round on T643. The first window and launch checks can continue separately in T910 and T844.

## Done when

- [ ] Check the current viewer and sample with Kit. Give Kit a small example that starts in Fit, enters zoom, pans diagonally and zooms out. Keep the original picture point under the gesture where bounds allow.
- [ ] Connect the shared primitive to Preview. Show the motion in T643 and record the owner’s feedback before writing checks. Keep Actual Size, Fit, page controls, keyboard shortcuts and recovery usable.
- [ ] After approval check interruption, reduced motion, both axes and all edges. Count reads during a gesture. Check stale finishes and both Linux targets. Record real trackpad coverage and landing separately.

## Log

- 2026-12-23T23:56Z started
